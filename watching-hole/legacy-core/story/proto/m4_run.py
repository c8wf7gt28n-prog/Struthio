"""m4_run.py - run the Cortex-M4 build in the Unicorn emulator and count the instructions each page change
executes (the compositor's method: visuals/artdir/layers_system/src/mcu_count.py). Needs the unicorn package:
    $S/venv_uc/bin/python m4_run.py build/m4/story_m4.Os.elf build/bank_big.bin 2000
An instruction count is not a cycle count; the chip memo converts with 1.1 to 1.6 cycles an instruction."""
import sys, struct, subprocess, json
from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_MODE_MCLASS, UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_SP, UC_ARM_REG_LR, UC_ARM_REG_PC

elf, bank, n = sys.argv[1], sys.argv[2], int(sys.argv[3])
b = open(elf, 'rb').read()
phoff, = struct.unpack_from('<I', b, 28)
phentsize, phnum = struct.unpack_from('<HH', b, 42)
uc = Uc(UC_ARCH_ARM, UC_MODE_THUMB | UC_MODE_MCLASS)
uc.mem_map(0x08000000, 0x100000)
uc.mem_map(0x20000000, 0x40000)
img = open(bank, 'rb').read()
size = (len(img) + 0xFFFFF) & ~0xFFFFF
uc.mem_map(0x60000000, size)
uc.mem_write(0x60000000, img)
for i in range(phnum):
    t, off, va, pa, fs, ms, fl, al = struct.unpack_from('<8I', b, phoff + i * phentsize)
    if t == 1 and fs:
        uc.mem_write(pa if pa != va else va, b[off:off + fs])
        if pa != va:
            uc.mem_write(va, b[off:off + fs])
syms, sizes = {}, {}
for line in subprocess.check_output(['llvm-nm', '-S', elf]).decode().splitlines():
    p = line.split()
    if len(p) == 4:
        syms[p[3]] = int(p[0], 16)
        sizes[p[3]] = int(p[1], 16)
    elif len(p) == 3:
        syms[p[2]] = int(p[0], 16)
r0 = syms['st_nand_read'] & ~1
r1 = r0 + sizes.get('st_nand_read', 0)
count = [0, 0]
minsp = [0x20040000]
TRACK_SP = '--sp' in sys.argv
def hook(uc, addr, size, user):
    count[0] += 1
    if TRACK_SP:
        sp = uc.reg_read(UC_ARM_REG_SP)
        if sp < minsp[0]:
            minsp[0] = sp
    if r0 <= addr < r1:
        count[1] += 1    # the byte copy that stands in for the SPI transfer: counted apart
uc.hook_add(UC_HOOK_CODE, hook)
RET = 0x08000000 + 0xFFF00   # a halt address inside flash
uc.mem_write(RET, b'\xfe\xe7')
def call(fn, *args):
    regs = [UC_ARM_REG_R0, UC_ARM_REG_R1]
    for r, a in zip(regs, args):
        uc.reg_write(r, a)
    uc.reg_write(UC_ARM_REG_SP, 0x20040000 - 16)
    uc.reg_write(UC_ARM_REG_LR, RET | 1)
    count[0] = count[1] = 0
    uc.emu_start(syms[fn] | 1, RET)
    return uc.reg_read(UC_ARM_REG_R0), count[0] - count[1]
r, c0 = call('m4_init')
assert r == 0, r
if '--page' in sys.argv:
    res = {}
    for k, name in enumerate(('subtitle', 'print', 'hand')):
        r1, c1 = call('m4_page_engine', k)
        r2, c2 = call('m4_page_draw', k)
        res[name] = dict(chars_filled=r1, engine_instructions=c1, chars_drawn=r2, draw_instructions=c2)
    print(json.dumps(res))
    sys.exit(0)
body, line = [], []
for i in range(n):
    r, c = call('m4_one', i, 0)
    body.append(c)
    r, c = call('m4_one', i, 1)
    line.append(c)
def stats(v):
    v = sorted(v)
    return dict(mean=round(sum(v) / len(v)), median=v[len(v) // 2], p95=v[int(len(v) * .95)], max=v[-1])
if TRACK_SP:
    print(json.dumps({'stack_bytes_max': 0x20040000 - 16 - minsp[0]}))
print(json.dumps({'note': 'instructions outside st_nand_read (its copy loop stands in for the SPI transfer)', 'elf': elf, 'moments': n, 'init_instructions': c0, 'page_change_instructions': stats(body),
                  'line_pick_instructions': stats(line)}))
