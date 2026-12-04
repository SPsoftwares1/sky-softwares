//! DK Core 001 Zig kernel, exported through a narrow C ABI.

/// Status codes:
///   0 = success
///   1 = output pointer was null
///   2 = left input pointer was null for a non-empty input
///   3 = right input pointer was null for a non-empty input
///
/// For len == 0, input pointers are not dereferenced.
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

test "known dot product" {
    const lhs = [_]u64{ 1, 2, 3 };
    const rhs = [_]u64{ 4, 5, 6 };
    var output: u64 = 0;
    const status = dk_dot_u64_wrapping(&lhs, &rhs, lhs.len, &output);
    try @import("std").testing.expectEqual(@as(i32, 0), status);
    try @import("std").testing.expectEqual(@as(u64, 32), output);
}

test "empty input returns zero" {
    var output: u64 = 99;
    const status = dk_dot_u64_wrapping(null, null, 0, &output);
    try @import("std").testing.expectEqual(@as(i32, 0), status);
    try @import("std").testing.expectEqual(@as(u64, 0), output);
}

test "null output is rejected" {
    const status = dk_dot_u64_wrapping(null, null, 0, null);
    try @import("std").testing.expectEqual(@as(i32, 1), status);
}

test "wrapping arithmetic is deterministic" {
    const lhs = [_]u64{std_max()};
    const rhs = [_]u64{2};
    var output: u64 = 0;
    const status = dk_dot_u64_wrapping(&lhs, &rhs, lhs.len, &output);
    try @import("std").testing.expectEqual(@as(i32, 0), status);
    try @import("std").testing.expectEqual(@as(u64, std_max() - 1), output);
}

fn std_max() u64 {
    return 0xffffffffffffffff;
}
