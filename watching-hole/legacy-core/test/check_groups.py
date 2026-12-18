"""Run each core test group in isolation and report every failure."""
from pathlib import Path
import re
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
build = root / "build"
build.mkdir(exist_ok=True)
suite = (root / "test" / "test_core.c").read_text(encoding="utf-8")
groups = re.findall(r"^\s*(test_\w+)\(\);\s*$", suite.split("int main(void)")[-1], re.M)
if not groups or len(groups) != len(set(groups)):
    sys.exit("Cannot identify the test groups in test_core.c")

# Include the original functions, including their assertions. Each gets a fresh
# process because CHECK() exits immediately on failure in the original suite.
source = build / "check_groups.c"
source.write_text(
    '#define main archived_suite_main\n#include "../test/test_core.c"\n#undef main\n'
    'int main(int argc, char **argv) {\n    if (argc != 2) return 2;\n'
    + ''.join(f'    if (!strcmp(argv[1], "{g}")) {{ {g}(); return 0; }}\n' for g in groups)
    + '    return 2;\n}\n', encoding="utf-8")
exe = build / "check_groups"
subprocess.run(["cc", "-std=c11", "-Wall", "-Wextra", "-Werror", "-O2", "-o", str(exe),
                *["core/" + name + ".c" for name in ("kas", "her", "look", "energy", "record", "berths")],
                "test/stub_render.c", str(source)], cwd=root, check=True)
failed = 0
for group in groups:
    result = subprocess.run([str(exe), group], cwd=root, capture_output=True, text=True)
    if result.returncode:
        failed += 1
        print(group, result.stderr.strip() or f"failed with exit code {result.returncode}")
    else:
        print(group, "PASS")
print(f"{len(groups) - failed} passed, {failed} failed")
sys.exit(int(bool(failed)))
