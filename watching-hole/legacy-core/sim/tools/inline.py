"""inline.py - make the browser proof into one file, or write kas.wasm.js.

    python3 -I sim/tools/inline.py            writes sim/dist/index.html: index.html with
                                             sim.js and kas.wasm (as base64) inlined, one
                                             page that can be published as it is
    python3 -I sim/tools/inline.py --wasm-js writes sim/kas.wasm.js: kas.wasm as base64 in
                                             a script, so sim/index.html also works opened
                                             from disk (browsers refuse fetch on file://)

Standard library only, no network. Paths are found from this file's place, so it
runs from any directory.
"""
import base64
import pathlib
import sys

SIM = pathlib.Path(__file__).resolve().parent.parent
SCRIPT_TAG = '<script src="sim.js"></script>'


def wasm_b64():
    wasm = SIM / "kas.wasm"
    if not wasm.is_file():
        sys.exit("inline.py: %s is missing; run 'make wasm' first" % wasm)
    data = wasm.read_bytes()
    if data[:4] != b"\0asm":
        sys.exit("inline.py: %s is not WebAssembly" % wasm)
    return base64.b64encode(data).decode("ascii")


def script(body):
    # Nothing inside may close the script element early.
    return "<script>\n" + body.replace("</", "<\\/") + "\n</script>"


def write_wasm_js():
    out = SIM / "kas.wasm.js"
    out.write_text("/* kas.wasm as base64, made by sim/tools/inline.py; for pages opened from disk. */\n"
                   "window.KAS_WASM_B64 = \"" + wasm_b64() + "\";\n", encoding="utf-8")
    print("wrote %s" % out)


def write_dist():
    html = (SIM / "index.html").read_text(encoding="utf-8")
    js = (SIM / "sim.js").read_text(encoding="utf-8")
    if html.count(SCRIPT_TAG) != 1:
        sys.exit("inline.py: index.html must load sim.js exactly once as %s" % SCRIPT_TAG)
    inlined = (script('window.KAS_WASM_B64 = "' + wasm_b64() + '";') + "\n" + script(js))
    page = html.replace(SCRIPT_TAG, inlined)
    dist = SIM / "dist"
    dist.mkdir(exist_ok=True)
    out = dist / "index.html"
    out.write_text(page, encoding="utf-8")
    print("wrote %s (%d bytes)" % (out, len(page.encode("utf-8"))))


def main(argv):
    if argv[1:] == ["--wasm-js"]:
        write_wasm_js()
    elif argv[1:] == []:
        write_dist()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv)
