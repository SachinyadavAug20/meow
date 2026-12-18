const greet: []u8 = "Hello, Meow!";

pub fn main() !void {
    std.debug.print("{s}\n", .{greet});
}
