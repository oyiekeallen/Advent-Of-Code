//! By convention, root.zig is the root source file when making a library.
const std = @import("std");

pub fn readFile(file_path: []const u8) ![]u8 {
    const io = std.io;
    var file = try std.Io.Dir.cwd().openFile(io, file_path, .{}) catch |err| {
        std.log.err("Failed to open file : {s} with error: {s}", .{ file_path, err });
        return;
    };

    defer file.close();

    var gpa = std.heap.GeneralPurposeAllocator(.{ .thread_safe = true }){};
    const allocator = gpa.allocator();
    defer gpa.deinit();

    while (file.reader().readUntilDelimiterOrEofAlloc(allocator, '\n', std.math.maxInt(usize)) catch |err| {
        std.log.err("Failed to read line: {s}", .{@errorName(err)});
        return;
    }) |line| {
        defer allocator.free(line);
        std.debug.print("{s}\n", .{line});
    }

    return "success";
}

test "valid input succeeds" {
    try std.testing.expect(std.mem.eql(readFile("./test.txt"), "success") == true);
}
