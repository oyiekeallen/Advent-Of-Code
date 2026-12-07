const std = @import("std");
const expect = std.testing.expect;
const part_a = @import("part_a.zig");
const calculateFloor = part_a.calculate_floor;

const part_b = @import("part_b.zig");
const calculateBasementEntry = part_b.calculateBasementEntry;

test "always succeeds" {
    try expect(true);
}

test "Test calculate floor" {
    const expectEqual = std.testing.expectEqual;

    try expectEqual(@as(i32, 0), calculateFloor("(())"));
    try expectEqual(@as(i32, 0), calculateFloor("()()"));

    try expectEqual(@as(i32, 3), calculateFloor("((("));
    try expectEqual(@as(i32, 3), calculateFloor("(()(()("));
    try expectEqual(@as(i32, 3), calculateFloor("))((((("));

    try expectEqual(@as(i32, -1), calculateFloor("())"));
    try expectEqual(@as(i32, -1), calculateFloor("))("));

    try expectEqual(@as(i32, -3), calculateFloor(")))"));
    try expectEqual(@as(i32, -3), calculateFloor(")())())"));
}

test "Test when santa got the basement" {
    try std.testing.expectEqual(@as(?usize, 1), calculateBasementEntry(")"));
    try std.testing.expectEqual(@as(?usize, 5), calculateBasementEntry("()())"));
}
