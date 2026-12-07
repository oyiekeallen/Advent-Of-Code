const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});

    // 1. Define the library module pointing to src/root.zig
    const lib_mod = b.addModule("not_quite_lisp", .{
        .root_source_file = b.path("src/root.zig"),
        .target = target,
        .optimize = optimize,
    });

    // 2. Build the static library from lib_mod
    const lib = b.addLibrary(.{
        .linkage = .static,
        .name = "not_quite_lisp",
        .root_module = lib_mod,
    });
    b.installArtifact(lib);

    // 3. Build the executable and give it access to "not_quite_lisp"
    const exe_mod = b.addModule("exe", .{
        .root_source_file = b.path("src/main.zig"),
        .target = target,
        .optimize = optimize,
    });
    exe_mod.addImport("not_quite_lisp", lib_mod);

    const exe = b.addExecutable(.{
        .name = "not_quite_lisp",
        .root_module = exe_mod,
    });
    b.installArtifact(exe);

    // 4. Run step (`zig build run`)
    const run_cmd = b.addRunArtifact(exe);
    run_cmd.step.dependOn(b.getInstallStep());
    const run_step = b.step("run", "Run the app");
    run_step.dependOn(&run_cmd.step);

    // 5. Test step (`zig build test`)
    const lib_unit_tests = b.addTest(.{
        .root_module = lib_mod,
    });
    const run_lib_unit_tests = b.addRunArtifact(lib_unit_tests);
    const test_step = b.step("test", "Run unit tests");
    test_step.dependOn(&run_lib_unit_tests.step);
}
