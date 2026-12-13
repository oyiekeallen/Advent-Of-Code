const std = @import("std");
const _2025AOC = @import("_2025AOC");

pub fn main() !void {
    // Prints to stderr, ignoring potential errors.
    std.debug.print("All your {s} are belong to us.\n", .{"codebase"});
    std.debug.print("Call to readFile is {s}\n", .{_2025AOC.readFile("test.txt")});
}
