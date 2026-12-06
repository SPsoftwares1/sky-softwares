//! Death Knight native kernels, exported through a narrow C ABI.

const std = @import("std");

export fn dk_dot_u64_wrapping(
    left: ?[*]const u64,
    right: ?[*]const u64,
    len: usize,
    output: ?*u64,
) callconv(.c) i32 {
    const out = output orelse return 1;
    if (len == 0) {
        out.* = 0;
        return 0;
    }

    const lhs = left orelse return 2;
    const rhs = right orelse return 3;

    var sum: u64 = 0;
    for (0..len) |index| {
        sum = sum +% (lhs[index] *% rhs[index]);
    }
    out.* = sum;
    return 0;
}

/// Propagate a batch of newly known facts through a CSR fact-to-rule index.
///
/// Each fact's watcher range contains the rules that use it as a premise.
/// remaining[rule] is decremented once per newly observed premise; a rule is
/// emitted exactly when its counter reaches zero.
///
/// Status: 0 success, 1 missing remaining counters, 2 missing offsets,
/// 3 missing watcher IDs, 4 missing fact IDs, 5 missing ready output,
/// 6 missing ready-count output, 7 invalid CSR offsets, 8 fact ID out of range,
/// 9 rule ID out of range, 10 premise counter underflow, 11 ready overflow.
export fn dk_activate_rules(
    remaining: ?[*]usize,
    rule_count: usize,
    watcher_offsets: ?[*]const usize,
    atom_count: usize,
    watcher_rules: ?[*]const usize,
    edge_count: usize,
    fact_ids: ?[*]const usize,
    fact_count: usize,
    ready_rules: ?[*]usize,
    ready_capacity: usize,
    ready_count: ?*usize,
) callconv(.c) i32 {
    const ready_len = ready_count orelse return 6;
    ready_len.* = 0;
    if (rule_count == 0 or fact_count == 0) return 0;

    const counters = remaining orelse return 1;
    const offsets = watcher_offsets orelse return 2;
    const edges = if (edge_count == 0) null else watcher_rules orelse return 3;
    const facts = fact_ids orelse return 4;
    const output = if (ready_capacity == 0) null else ready_rules orelse return 5;

    if (offsets[0] != 0 or offsets[atom_count] != edge_count) return 7;
    for (0..atom_count) |atom_id| {
        if (offsets[atom_id] > offsets[atom_id + 1] or offsets[atom_id + 1] > edge_count) {
            return 7;
        }
    }
    for (0..fact_count) |fact_index| {
        if (facts[fact_index] >= atom_count) return 8;
    }
    for (0..edge_count) |edge_index| {
        if (edges.?[edge_index] >= rule_count) return 9;
    }

    for (0..fact_count) |fact_index| {
        const atom_id = facts[fact_index];
        for (offsets[atom_id]..offsets[atom_id + 1]) |edge_index| {
            const rule_id = edges.?[edge_index];
            if (counters[rule_id] == 0) return 10;
            counters[rule_id] -= 1;
            if (counters[rule_id] == 0) {
                if (ready_len.* >= ready_capacity) return 11;
                output.?[ready_len.*] = rule_id;
                ready_len.* += 1;
            }
        }
    }
    return 0;
}

/// Dread action phases: idle=0, proposed=1, verified=2, executed=3, rejected=4.
/// Status: 0 allowed, 1 unknown phase, 2 illegal transition, 3 verification gate denied.
export fn dk_formal_action_gate(
    current: u32,
    next: u32,
    proof_verified: u8,
    safety_checked: u8,
) callconv(.c) i32 {
    if (current > 4 or next > 4) return 1;
    const allowed = switch (current) {
        0 => next == 1,
        1 => next == 2 or next == 4,
        2 => next == 3,
        else => false,
    };
    if (!allowed) return 2;
    if ((current == 1 and next == 2) or (current == 2 and next == 3)) {
        if (proof_verified != 1 or safety_checked != 1) return 3;
    }
    return 0;
}

test "formal action gate requires both gates before verification and execution" {
    try std.testing.expectEqual(@as(i32, 3), dk_formal_action_gate(1, 2, 1, 0));
    try std.testing.expectEqual(@as(i32, 0), dk_formal_action_gate(1, 2, 1, 1));
    try std.testing.expectEqual(@as(i32, 3), dk_formal_action_gate(2, 3, 0, 1));
    try std.testing.expectEqual(@as(i32, 0), dk_formal_action_gate(2, 3, 1, 1));
}

test "formal action gate rejects illegal and terminal transitions" {
    try std.testing.expectEqual(@as(i32, 2), dk_formal_action_gate(0, 3, 1, 1));
    try std.testing.expectEqual(@as(i32, 2), dk_formal_action_gate(3, 1, 1, 1));
    try std.testing.expectEqual(@as(i32, 2), dk_formal_action_gate(4, 3, 1, 1));
    try std.testing.expectEqual(@as(i32, 1), dk_formal_action_gate(8, 1, 1, 1));
}

test "known dot product" {
    const lhs = [_]u64{ 1, 2, 3 };
    const rhs = [_]u64{ 4, 5, 6 };
    var output: u64 = 0;
    const status = dk_dot_u64_wrapping(&lhs, &rhs, lhs.len, &output);
    try std.testing.expectEqual(@as(i32, 0), status);
    try std.testing.expectEqual(@as(u64, 32), output);
}

test "empty dot product returns zero" {
    var output: u64 = 99;
    const status = dk_dot_u64_wrapping(null, null, 0, &output);
    try std.testing.expectEqual(@as(i32, 0), status);
    try std.testing.expectEqual(@as(u64, 0), output);
}

test "null dot product output is rejected" {
    const status = dk_dot_u64_wrapping(null, null, 0, null);
    try std.testing.expectEqual(@as(i32, 1), status);
}

test "wrapping dot product arithmetic is deterministic" {
    const lhs = [_]u64{std.math.maxInt(u64)};
    const rhs = [_]u64{2};
    var output: u64 = 0;
    const status = dk_dot_u64_wrapping(&lhs, &rhs, lhs.len, &output);
    try std.testing.expectEqual(@as(i32, 0), status);
    try std.testing.expectEqual(@as(u64, std.math.maxInt(u64) - 1), output);
}

test "agenda kernel decrements premise counters and emits ready rules" {
    const offsets = [_]usize{ 0, 1, 3, 4 };
    const watcher_rules = [_]usize{ 0, 0, 1, 2 };
    const facts = [_]usize{ 0, 1 };
    var remaining = [_]usize{ 2, 1, 1 };
    var ready = [_]usize{ 0, 0, 0 };
    var ready_count: usize = 0;

    const status = dk_activate_rules(
        &remaining,
        remaining.len,
        &offsets,
        3,
        &watcher_rules,
        watcher_rules.len,
        &facts,
        facts.len,
        &ready,
        ready.len,
        &ready_count,
    );
    try std.testing.expectEqual(@as(i32, 0), status);
    try std.testing.expectEqual(@as(usize, 2), ready_count);
    try std.testing.expectEqualSlices(usize, &[_]usize{ 0, 1 }, ready[0..ready_count]);
    try std.testing.expectEqualSlices(usize, &[_]usize{ 0, 0, 1 }, &remaining);
}

test "zero rules or zero facts do not require work buffers" {
    var ready_count: usize = 99;
    const status = dk_activate_rules(null, 0, null, 0, null, 0, null, 0, null, 0, &ready_count);
    try std.testing.expectEqual(@as(i32, 0), status);
    try std.testing.expectEqual(@as(usize, 0), ready_count);
}
