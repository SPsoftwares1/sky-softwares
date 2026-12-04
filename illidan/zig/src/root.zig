const std = @import("std");

/// Returns v_2(a - b). The value 255 represents +infinity (a == b).
pub export fn illidan_v2_valuation(a: u64, b: u64) callconv(.C) u8 {
    const difference = a ^ b;
    if (difference == 0) return 255;
    return @intCast(@ctz(difference));
}

/// Returns the 2-adic distance |a - b|_2.
pub export fn illidan_distance_2(a: u64, b: u64) callconv(.C) f64 {
    const difference = a ^ b;
    if (difference == 0) return 0.0;
    const order: f64 = @floatFromInt(@ctz(difference));
    return @exp2(-order);
}

test "valuation counts matching low-order bits" {
    try std.testing.expectEqual(@as(u8, 3), illidan_v2_valuation(7, 15));
    try std.testing.expectEqual(@as(u8, 0), illidan_v2_valuation(0, 1));
    try std.testing.expectEqual(@as(u8, 255), illidan_v2_valuation(42, 42));
}

test "distance follows the 2-adic definition" {
    try std.testing.expectApproxEqAbs(@as(f64, 0.125), illidan_distance_2(7, 15), 1e-12);
    try std.testing.expectEqual(@as(f64, 1.0), illidan_distance_2(0, 1));
    try std.testing.expectEqual(@as(f64, 0.0), illidan_distance_2(9, 9));
}

test "large numerical difference can be 2-adically small" {
    try std.testing.expectApproxEqAbs(@as(f64, 0.0000000000000002220446049250313), illidan_distance_2(0, 1 << 52), 1e-27);
}
