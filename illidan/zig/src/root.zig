const std = @import("std");
const symbolic = @import("symbolic.zig");

pub export fn illidan_v2_valuation(a: u64, b: u64) callconv(.C) u8 {
    const d = a ^ b;
    if (d == 0) return 255;
    return @intCast(@ctz(d));
}
pub export fn illidan_distance_2(a: u64, b: u64) callconv(.C) f64 {
    const d = a ^ b;
    if (d == 0) return 0.0;
    const order: f64 = @floatFromInt(@ctz(d));
    return @exp2(-order);
}
test "valuation counts matching low-order bits" {
    try std.testing.expectEqual(@as(u8, 3), illidan_v2_valuation(7, 15));
    try std.testing.expectEqual(@as(u8, 0), illidan_v2_valuation(0, 1));
    try std.testing.expectEqual(@as(u8, 255), illidan_v2_valuation(42, 42));
}
test "2-adic distance" {
    try std.testing.expectApproxEqAbs(@as(f64, 0.125), illidan_distance_2(7, 15), 1e-12);
    try std.testing.expectEqual(@as(f64, 1.0), illidan_distance_2(0, 1));
    try std.testing.expectEqual(@as(f64, 0.0), illidan_distance_2(9, 9));
}
test "large difference can be 2-adically small" {
    try std.testing.expectApproxEqAbs(@as(f64, 0.0000000000000002220446049250313), illidan_distance_2(0, 1 << 52), 1e-27);
}
test "symbolic expression kernel is linked into test graph" {
    _ = symbolic.Expr;
}
