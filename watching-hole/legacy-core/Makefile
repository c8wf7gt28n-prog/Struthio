# Kasandra, the browser proof of the Berths.
#
#   make test     native tests with the host compiler:
#                   test/test_core.c, the core with test/stub_render.c (the tests
#                   read the stub's copy of each scene, so they always link it);
#                   then, when the real renderer is present (core/scene.c and the
#                   rest), test/smoke_core.c, the core with the real renderer
#   make smoke    only the second of those
#   make wasm     build/sim/kas.wasm from core/*.c and sim/glue.c (freestanding,
#                 no imports), and build/sim/kas.wasm.js, the same bytes so the
#                 page also works opened from disk (file://)
#   make dist     build/sim/dist/index.html with sim.js and the wasm inlined,
#                 one file that can be published as one page
#   make parity   compare the replay digest across native C and rebuilt wasm
#   make simtest  drive the page headless (Playwright) and take screenshots
#   make simevening  the scripted first evening on the rebuilt page, headless,
#                 a screenshot at every step (test/sim_evening.js)
#   make evening  the same evening natively, core and renderer: every frame as
#                 PBM in build/evening, one line per frame on stdout
#   make dump     build/render_dump, the renderer's sample plates (PBM)
#   make          test, wasm and dist
#   make clean

CC      ?= cc
CLANG   ?= clang
PYTHON  ?= python3
NODE    ?= node
OUT     := build

CFLAGS  := -std=c11 -Wall -Wextra -Werror -O2

# The life (the core builder's files) and the renderer (every other core file).
LIFE    := $(wildcard core/kas.c core/her.c core/look.c core/energy.c core/record.c core/berths.c)
RENDER  := $(filter-out $(LIFE),$(wildcard core/*.c))
HEADERS := $(wildcard core/*.h)

# ---- wasm -------------------------------------------------------------------
# One clang call compiles and links. The exports are named in sim/glue.c with
# export_name attributes (init, valid, step, fb, state, state_size, state_cap,
# energy, debug, rec_count, rec_get); wasm-ld exports the memory itself.
WASM_SRC := $(wildcard core/*.c) sim/glue.c
WASM_TARGET ?= --target=wasm32
WFLAGS   := $(WASM_TARGET) -nostdlib -ffreestanding -O2 -std=c11 -Wall -Wextra -Werror
WLDFLAGS := -Wl,--no-entry -Wl,--export-memory -Wl,-z,stack-size=131072 -Wl,--strip-debug

.PHONY: all test smoke wasm dist parity simtest simevening evening dump clean
all: test wasm dist

# ---- native tests -------------------------------------------------------------
TEST_BINS := $(OUT)/test_core
ifneq ($(RENDER),)
TEST_BINS += $(OUT)/smoke_core
endif

test: $(TEST_BINS)
	@for t in $(TEST_BINS); do echo "== $$t"; ./$$t || exit 1; done

smoke: $(OUT)/smoke_core
	./$(OUT)/smoke_core

$(OUT)/test_core: $(LIFE) test/stub_render.c test/test_core.c $(HEADERS)
	@mkdir -p $(OUT)
	$(CC) $(CFLAGS) -o $@ $(LIFE) test/stub_render.c test/test_core.c

$(OUT)/smoke_core: $(LIFE) $(RENDER) test/smoke_core.c $(HEADERS)
	@mkdir -p $(OUT)
	$(CC) $(CFLAGS) -o $@ $(LIFE) $(RENDER) test/smoke_core.c

$(OUT)/render_dump: $(RENDER) test/render_dump.c $(HEADERS)
	@mkdir -p $(OUT)
	$(CC) $(CFLAGS) -Icore -o $@ $(RENDER) test/render_dump.c

dump: $(OUT)/render_dump
	./$(OUT)/render_dump $(OUT)/render

$(OUT)/evening_dump: $(LIFE) $(RENDER) test/evening_dump.c $(HEADERS)
	@mkdir -p $(OUT)
	$(CC) $(CFLAGS) -o $@ $(LIFE) $(RENDER) test/evening_dump.c

evening: $(OUT)/evening_dump
	@mkdir -p $(OUT)/evening
	./$(OUT)/evening_dump $(OUT)/evening

# ---- the browser ----------------------------------------------------------------
# Leave the recovered sim/ intact, even after `make clean`.
SIM := $(OUT)/sim
SIM_FILES := $(SIM)/index.html $(SIM)/sim.js $(SIM)/tools/inline.py
wasm: $(SIM)/kas.wasm.js $(SIM_FILES)

# After linking, node (when there is one) checks that the module imports nothing.
WASM_CHECK := const m = new WebAssembly.Module(require("fs").readFileSync(process.argv[1])); const i = WebAssembly.Module.imports(m); if (i.length) { console.error("kas.wasm imports:", i); process.exit(1); } console.log("kas.wasm: no imports; exports", WebAssembly.Module.exports(m).map(e => e.name).join(" "));

.DELETE_ON_ERROR:

$(SIM)/kas.wasm: $(WASM_SRC) $(HEADERS)
	@mkdir -p $(@D)
	$(CLANG) $(WFLAGS) $(WLDFLAGS) -o $@ $(WASM_SRC)
	@if command -v $(NODE) >/dev/null 2>&1; then $(NODE) -e '$(WASM_CHECK)' $@; fi

$(SIM)/index.html $(SIM)/tools/inline.py: $(SIM)/%: sim/%
	@mkdir -p $(@D)
	cp $< $@

# The recovered and current save structures differ. Keep browser slots apart.
$(SIM)/sim.js: sim/sim.js
	@mkdir -p $(@D)
	sed 's/kasandra\.life\.v1/kasandra.life.berths2/g; s/kasandra\.prefs\.v1/kasandra.prefs.berths2/g' $< > $@

$(SIM)/kas.wasm.js: $(SIM)/kas.wasm $(SIM)/tools/inline.py
	$(PYTHON) -I $(SIM)/tools/inline.py --wasm-js

dist: $(SIM)/dist/index.html

$(SIM)/dist/index.html: $(SIM_FILES) $(SIM)/kas.wasm
	$(PYTHON) -I $(SIM)/tools/inline.py

$(OUT)/review_check: $(WASM_SRC) $(HEADERS) test/review_check.c
	@mkdir -p $(OUT)
	$(CC) $(CFLAGS) -o $@ $(LIFE) $(RENDER) test/review_check.c

parity: $(OUT)/review_check $(SIM)/kas.wasm
	$(NODE) test/review_wasm.js $(SIM)/kas.wasm $(OUT)/inputs.bin $(OUT)/review_check

# Playwright is looked for beside node's own global modules.
NODE_MODS = NODE_PATH="$$($(NODE) -e 'process.stdout.write(require("path").join(process.execPath, "../../lib/node_modules"))'):$$NODE_PATH"

simtest: wasm dist
	$(NODE_MODS) $(NODE) test/sim_page.js

simevening: wasm dist
	$(NODE_MODS) $(NODE) test/sim_evening.js

clean:
	rm -rf $(OUT)
