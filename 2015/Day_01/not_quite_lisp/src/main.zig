const std = @import("std");
const part_a = @import("part_a.zig");
const part_b = @import("part_b.zig");

pub fn main(init: std.process.Init) !void {
    std.debug.print("Hello, Zig\n", .{});

    var buf: [64 * 1024]u8 = undefined;
    const input = try std.Io.Dir.cwd().readFile(init.io, "input.txt", &buf);

    const floor = part_a.calculate_floor(input);
    const basement = part_b.calculateBasementEntry(input) orelse 0;

    std.debug.print("Floor is : {d} and got to basement at {d}\n", .{ floor, basement });
}
