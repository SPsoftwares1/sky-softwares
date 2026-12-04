const std = @import("std");

pub const Binary = struct { left: *const Expr, right: *const Expr };
pub const Expr = union(enum) {
    constant: i128,
    variable: []const u8,
    add: Binary,
    sub: Binary,
    mul: Binary,
};
pub const LinearForm = struct { coefficient: i128, constant: i128 };
pub const SolveError = error{ UnknownVariable, NonLinearExpression, Overflow };

pub fn makeConstant(a: std.mem.Allocator, value: i128) !*Expr {
    const n = try a.create(Expr);
    n.* = .{ .constant = value };
    return n;
}
pub fn makeVariable(a: std.mem.Allocator, name: []const u8) !*Expr {
    if (name.len == 0) return error.EmptyVariableName;
    const n = try a.create(Expr);
    n.* = .{ .variable = name };
    return n;
}
pub fn makeBinary(a: std.mem.Allocator, op: enum { add, sub, mul }, lhs: *const Expr, rhs: *const Expr) !*Expr {
    const n = try a.create(Expr);
    n.* = switch (op) {
        .add => .{ .add = .{ .left = lhs, .right = rhs } },
        .sub => .{ .sub = .{ .left = lhs, .right = rhs } },
        .mul => .{ .mul = .{ .left = lhs, .right = rhs } },
    };
    return n;
}
pub fn evaluate(e: *const Expr, variable: []const u8, x: i128) SolveError!i128 {
    return switch (e.*) {
        .constant => |v| v,
        .variable => |name| if (std.mem.eql(u8, name, variable)) x else error.UnknownVariable,
        .add => |b| std.math.add(i128, try evaluate(b.left, variable, x), try evaluate(b.right, variable, x)) catch error.Overflow,
        .sub => |b| std.math.sub(i128, try evaluate(b.left, variable, x), try evaluate(b.right, variable, x)) catch error.Overflow,
        .mul => |b| std.math.mul(i128, try evaluate(b.left, variable, x), try evaluate(b.right, variable, x)) catch error.Overflow,
    };
}
pub fn linearize(e: *const Expr, variable: []const u8) SolveError!LinearForm {
    return switch (e.*) {
        .constant => |v| .{ .coefficient = 0, .constant = v },
        .variable => |name| if (std.mem.eql(u8, name, variable)) .{ .coefficient = 1, .constant = 0 } else error.UnknownVariable,
        .add => |b| blk: {
            const l = try linearize(b.left, variable);
            const r = try linearize(b.right, variable);
            break :blk .{
                .coefficient = std.math.add(i128, l.coefficient, r.coefficient) catch return error.Overflow,
                .constant = std.math.add(i128, l.constant, r.constant) catch return error.Overflow,
            };
        },
        .sub => |b| blk: {
            const l = try linearize(b.left, variable);
            const r = try linearize(b.right, variable);
            break :blk .{
                .coefficient = std.math.sub(i128, l.coefficient, r.coefficient) catch return error.Overflow,
                .constant = std.math.sub(i128, l.constant, r.constant) catch return error.Overflow,
            };
        },
        .mul => |b| blk: {
            const l = try linearize(b.left, variable);
            const r = try linearize(b.right, variable);
            if (l.coefficient != 0 and r.coefficient != 0) return error.NonLinearExpression;
            const lt = std.math.mul(i128, l.coefficient, r.constant) catch return error.Overflow;
            const rt = std.math.mul(i128, r.coefficient, l.constant) catch return error.Overflow;
            const c = std.math.add(i128, lt, rt) catch return error.Overflow;
            const k = std.math.mul(i128, l.constant, r.constant) catch return error.Overflow;
            break :blk .{ .coefficient = c, .constant = k };
        },
    };
}
/// Left Glaive derives a candidate; Right Glaive verifies it against the original expression.
pub fn solveLinear(e: *const Expr, variable: []const u8, target: i128) SolveError!?i128 {
    const f = try linearize(e, variable);
    if (f.coefficient == 0) return null;
    const delta = std.math.sub(i128, target, f.constant) catch return error.Overflow;
    if (f.coefficient == -1 and delta == std.math.minInt(i128)) return error.Overflow;
    if (@rem(delta, f.coefficient) != 0) return null;
    const candidate = @divTrunc(delta, f.coefficient);
    if (try evaluate(e, variable, candidate) != target) return null;
    return candidate;
}

test "linear inversion derives and verifies candidate" {
    var arena = std.heap.ArenaAllocator.init(std.testing.allocator);
    defer arena.deinit();
    const a = arena.allocator();
    const x = try makeVariable(a, "x");
    const two = try makeConstant(a, 2);
    const three = try makeConstant(a, 3);
    const scaled = try makeBinary(a, .mul, two, x);
    const expression = try makeBinary(a, .add, scaled, three);
    try std.testing.expectEqual(@as(?i128, 5), try solveLinear(expression, "x", 13));
    try std.testing.expectEqual(@as(?i128, null), try solveLinear(expression, "x", 12));
}
test "negative coefficient inversion" {
    var arena = std.heap.ArenaAllocator.init(std.testing.allocator);
    defer arena.deinit();
    const a = arena.allocator();
    const x = try makeVariable(a, "x");
    const minus_one = try makeConstant(a, -1);
    const four = try makeConstant(a, 4);
    const neg_x = try makeBinary(a, .mul, minus_one, x);
    const expression = try makeBinary(a, .add, neg_x, four);
    try std.testing.expectEqual(@as(?i128, -7), try solveLinear(expression, "x", 11));
}
test "nonlinear product is rejected" {
    var arena = std.heap.ArenaAllocator.init(std.testing.allocator);
    defer arena.deinit();
    const a = arena.allocator();
    const x = try makeVariable(a, "x");
    const square = try makeBinary(a, .mul, x, x);
    try std.testing.expectError(error.NonLinearExpression, solveLinear(square, "x", 9));
}
test "unknown variable is rejected" {
    var arena = std.heap.ArenaAllocator.init(std.testing.allocator);
    defer arena.deinit();
    const a = arena.allocator();
    const x = try makeVariable(a, "x");
    try std.testing.expectError(error.UnknownVariable, linearize(x, "y"));
}
