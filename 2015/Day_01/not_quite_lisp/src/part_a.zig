pub fn calculate_floor(instructions: []const u8) i32 {
    var floor: i32 = 0;

    for (instructions) |char| {
        switch (char) {
            '(' => floor += 1,
            ')' => floor -= 1,
            else => {},
        }
    }
    return floor;
}
