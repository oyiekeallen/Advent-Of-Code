pub fn calculateBasementEntry(instructions: []const u8) ?usize {
    var floor: i32 = 0;

    for (instructions, 0..) |char, index| {
        if (floor == -1) {
            return index;
        }

        switch (char) {
            '(' => floor += 1,
            ')' => floor -= 1,
            else => {},
        }
    }

    return null;
}
