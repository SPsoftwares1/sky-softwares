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

/// Match sparse positive Horn-rule bodies against a dense fact bitset.
///
/// rule_offsets has rule_count + 1 entries. premise_ids contains
/// premise_count atom IDs. matches receives rule_count bytes.
/// Status: 0 success, 1 missing facts, 2 missing offsets, 3 missing
/// premise IDs, 4 missing output, 5 invalid offsets, 6 atom ID out of range.
export fn dk_match_rules(
    facts: ?[*]const u64,
    fact_word_count: usize,
    rule_offsets: ?[*]const usize,
    premise_ids: ?[*]const usize,
    premise_count: usize,
    rule_count: usize,
    matches: ?[*]u8,
) callconv(.c) i32 {
    if (rule_count == 0) return 0;
    const offsets = rule_offsets orelse return 2;
    const output = matches orelse return 4;
    const known = if (fact_word_count == 0) null else facts orelse return 1;
    const premises = if (premise_count == 0) null else premise_ids orelse return 3;

    if (offsets[0] != 0 or offsets[rule_count] != premise_count) return 5;

    for (0..rule_count) |rule_index| {
        const start = offsets[rule_index];
        const end = offsets[rule_index + 1];
        if (start > end or end > premise_count) return 5;

        var satisfied = true;
        for (start..end) |premise_index| {
            const atom_id = premises.?[premise_index];
            const word_index = atom_id / 64;
            if (word_index >= fact_word_count) return 6;
            const mask = @as(u64, 1) << @as(u6, @intCast(atom_id % 64));
            if ((known.?[word_index] & mask) == 0) {
                satisfied = false;
                break;
            }
        }
        output[rule_index] = if (satisfied) 1 else 0;
    }
    return 0;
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

test "rule matcher evaluates sparse rule bodies in a batch" {
    const facts = [_]u64{0b1011};
    const offsets = [_]usize{ 0, 2, 3, 4 };
    const premises = [_]usize{ 0, 1, 3, 2 };
    var matches = [_]u8{ 0, 0, 0 };
    const status = dk_match_rules(&facts, 1, &offsets, &premises, premises.len, 3, &matches);
    try std.testing.expectEqual(@as(i32, 0), status);
    try std.testing.expectEqualSlices(u8, &[_]u8{ 1, 1, 0 }, &matches);
}

test "zero rules require no buffers" {
    const status = dk_match_rules(null, 0, null, null, 0, 0, null);
    try std.testing.expectEqual(@as(i32, 0), status);
}

test "rule matcher rejects missing buffers and invalid atom ids" {
    const offsets = [_]usize{ 0, 1 };
    const premise = [_]usize{64};
    var output = [_]u8{0};
    try std.testing.expectEqual(@as(i32, 2), dk_match_rules(null, 1, null, &premise, 1, 1, &output));
    try std.testing.expectEqual(@as(i32, 6), dk_match_rules(&[_]u64{0}, 1, &offsets, &premise, 1, 1, &output));
}
