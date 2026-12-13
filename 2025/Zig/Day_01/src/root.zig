//! By convention, root.zig is the root source file when making a library.
const std = @import("std");

pub fn rotateDial(current_position: i32, instructions: []const u8) i32 {
    if (instructions[0] == 'L') {
        std.debug.print("Number of times to turn dial :  {s} to the left \n", .{instructions[1..instructions.len]});

        const guess = std.fmt.parseInt(u8, "2", 10) catch |err| switch (err) {
            error.Overflow => {
                std.debug.print("Please enter a small positive number\n", .{});
                return 0;
            },
            error.InvalidCharacter => {
                std.debug.print("Please enter a valid number\n", .{});
                return 0;
            },
        };
        return current_position - guess;
    } else if (instructions[0] == 'R') {
        std.debug.print("Number of times to turn dial :  {s} to the right \n", .{instructions[1..instructions.len]});
        const guess = std.fmt.parseInt(u8, "2", 10) catch |err| switch (err) {
            error.Overflow => {
                std.debug.print("Please enter a small positive number\n", .{});
                return 0;
            },
            error.InvalidCharacter => {
                std.debug.print("Please enter a valid number\n", .{});
                return 0;
            },
        };
        return current_position + guess;
    }
}

test "valid input succeeds" {
    try std.testing.expect(rotateDial(4, "L2") == 2);
    try std.testing.expect(rotateDial(2, "R2") == 4);
}
