CC ?= cc
PYTHON ?= python3
CFLAGS ?= -std=c11 -O2 -Wall -Wextra -Werror -pedantic
OUT := build
WORLD_SRC := world/src/world.c
WORLD_HDR := world/include/wh_world.h
NODE ?= node
ZIG ?= zig
WCC ?= $(ZIG) cc -target wasm32-freestanding
BASEINC := -Iworld/include -Ibuild -Igame -Ilegacy-core/core
INC := $(BASEINC) -DWH_HISTORY_CAP=1048576
SIM := world/src/world.c game/game.c
INK := game/section.c game/fixtures.c game/table.c game/berths.c game/tidechart.c game/bridges.c game/folio.c game/rooms.c game/district.c game/render.c game/wire.c game/night.c game/lock.c legacy-core/core/draw.c legacy-core/core/font.c
HEAD := game/engravings.inc game/patina.inc game/years.inc game/sill.inc game/longportrait.inc game/inner_room.inc game/inner.inc game/seep.inc game/thinking.inc game/diorama.inc game/house.inc game/key_ink.inc game/rounds.inc game/fabric.inc game/cat.inc game/occupied.inc game/geography.inc game/watershed.inc game/deep_section.inc game/survey_ink.inc game/afterlight.inc game/tin.inc game/dispatch.inc game/autonomy.inc game/climate.inc game/hours.inc game/visits.inc game/fieldnotes.inc game/living_ink.inc game/tin_ink.inc $(OUT)/captions.h game/sightlines.inc game/section.h $(wildcard game/fixtures.h) game/layers.inc game/compact.inc game/table.inc game/folio.h game/paper.inc game/six.inc game/address.inc game/ferry.inc game/return.inc game/game.h game/echoes.h game/night_shift.h $(WORLD_HDR) $(OUT)/atlas.h $(wildcard legacy-core/core/*.h)
WFLAGS := -g0 -Wl,--strip-all -Wl,--no-entry -Wl,--export-memory -nostdlib -ffreestanding -O2 -std=c11 -Wall -Wextra -Werror
TABLES := $(wildcard world/data/*.csv) world/tools/validate_world.py

.PHONY: all demo test validate legacy clean
all: words validate $(OUT)/world_demo $(OUT)/world_test $(OUT)/story_test $(OUT)/watch

$(OUT):
	mkdir -p $(OUT)

$(OUT)/world_demo: $(WORLD_SRC) world/src/demo.c $(WORLD_HDR) | $(OUT)
	$(CC) $(CFLAGS) -Iworld/include -o $@ $(WORLD_SRC) world/src/demo.c

$(OUT)/world_test: $(WORLD_SRC) world/test/test_world.c $(WORLD_HDR) | $(OUT)
	$(CC) $(CFLAGS) -Iworld/include -o $@ $(WORLD_SRC) world/test/test_world.c

demo: $(OUT)/world_demo
	./$(OUT)/world_demo

test: words validate $(OUT)/years_test $(OUT)/years_cap_test $(OUT)/inner_test $(OUT)/guards_test $(OUT)/lategates_test $(OUT)/house_test $(OUT)/rounds_test $(OUT)/fabric_test $(OUT)/watershed_test $(OUT)/geography_test $(OUT)/tin_test $(OUT)/autonomy_test $(OUT)/visits_test $(OUT)/hours_test $(OUT)/compact_test $(OUT)/layers_test $(OUT)/world_test $(OUT)/story_test $(OUT)/shift_test $(OUT)/absence_test $(OUT)/six_test $(OUT)/address_test $(OUT)/ferry_test $(OUT)/table_test $(OUT)/compare
	./$(OUT)/fabric_test
	./$(OUT)/years_test
	./$(OUT)/years_cap_test
	./$(OUT)/inner_test
	./$(OUT)/house_test
	./$(OUT)/lategates_test
	./$(OUT)/guards_test
	./$(OUT)/rounds_test
	./$(OUT)/watershed_test
	./$(OUT)/geography_test
	./$(OUT)/tin_test
	./$(OUT)/autonomy_test
	./$(OUT)/visits_test
	./$(OUT)/hours_test
	./$(OUT)/compact_test
	./$(OUT)/layers_test
	./$(OUT)/world_test
	./$(OUT)/story_test
	./$(OUT)/shift_test
	./$(OUT)/absence_test
	./$(OUT)/six_test
	./$(OUT)/address_test
	./$(OUT)/ferry_test
	./$(OUT)/table_test
	./$(OUT)/compare

validate: $(OUT)/atlas.h
	$(PYTHON) world/tools/validate_world.py world/data --expand

$(OUT)/atlas.h: $(TABLES) | $(OUT)
	$(PYTHON) world/tools/validate_world.py world/data --expand --header $@ --json $(OUT)/atlas.json

$(OUT)/fabric_test: $(HEAD) $(SIM) tests/fabric.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/fabric.c -o $@
$(OUT)/guards_test: $(HEAD) $(SIM) tests/guards.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/guards.c -o $@
$(OUT)/lategates_test: $(HEAD) $(SIM) tests/lategates.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/lategates.c -o $@
$(OUT)/years_test: $(HEAD) $(SIM) tests/years.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/years.c -o $@
# The same calendar test with a small journal, so a long absence fills it and rolls back.
$(OUT)/years_cap_test: $(HEAD) $(SIM) tests/years.c
	$(CC) $(CFLAGS) $(BASEINC) -DWH_HISTORY_CAP=16000 $(SIM) tests/years.c -o $@
$(OUT)/inner_test: $(HEAD) $(SIM) tests/inner.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/inner.c -o $@
$(OUT)/house_test: $(HEAD) $(SIM) tests/house.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/house.c -o $@
$(OUT)/rounds_test: $(HEAD) $(SIM) tests/rounds.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/rounds.c -o $@
$(OUT)/watershed_test: $(HEAD) $(SIM) tests/watershed.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/watershed.c -o $@
$(OUT)/geography_test: $(HEAD) $(WORLD_SRC) tests/geography.c
	$(CC) $(CFLAGS) $(INC) $(WORLD_SRC) tests/geography.c -o $@

$(OUT)/story_test: $(HEAD) $(SIM) tests/story.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/story.c -o $@

$(OUT)/shift_test: $(HEAD) $(SIM) tests/shift.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/shift.c -o $@

$(OUT)/six_test: $(HEAD) $(SIM) tests/six.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/six.c -o $@

$(OUT)/table_test: $(HEAD) $(SIM) tests/table.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/table.c -o $@

$(OUT)/ferry_test: $(HEAD) $(SIM) tests/ferry.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/ferry.c -o $@

$(OUT)/address_test: $(HEAD) $(SIM) tests/address.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/address.c -o $@

$(OUT)/absence_test: $(HEAD) $(SIM) tests/absence.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/absence.c -o $@

$(OUT)/compare: $(HEAD) $(SIM) $(INK) tests/compare.c tests/window_captions.h
	$(CC) $(CFLAGS) $(INC) $(SIM) $(INK) tests/compare.c -o $@

$(OUT)/captions.h: $(TABLES) | $(OUT)
	$(PYTHON) world/tools/validate_world.py world/data --expand --captions $@

$(OUT)/watch: $(HEAD) $(SIM) $(INK) game/host.c $(OUT)/captions.h
	$(CC) $(CFLAGS) $(INC) $(SIM) $(INK) game/host.c -o $@

$(OUT)/watch.wasm: Makefile $(HEAD) $(SIM) $(INK) game/freestanding.c
	$(WCC) $(WFLAGS) $(INC) $(SIM) $(INK) game/freestanding.c -o $@

.PHONY: play wasm html bundle parity browser-test plates bank check-bank
play: $(OUT)/watch
	./$(OUT)/watch
wasm: $(OUT)/watch.wasm
plates:
	$(NODE) tools/plates.js
html: bundle
$(OUT)/atlas.json: $(OUT)/atlas.h
	@test -f $@ || $(PYTHON) world/tools/validate_world.py world/data --expand --json $@
bundle: words $(OUT)/atlas.json $(OUT)/watch.wasm
	$(NODE) tools/bundle.js
bank: $(OUT)/atlas.json $(OUT)/watch.wasm
	$(NODE) tools/bank.js $(OUT)/panel-bank
.PHONY: compact-bank press press-test sequence
compact-bank: $(OUT)/atlas.json $(OUT)/watch.wasm
	BANK_MB=256 $(NODE) tools/bank.js $(OUT)/panel-256
press: bundle
	$(NODE) tools/press.js
press-test:
	$(NODE) tests/masters.js
	$(NODE) tests/sections.js
	$(NODE) tests/press.js
	$(NODE) tests/pressnight.js
	$(NODE) tests/yearpress.js
	$(NODE) tests/innerpress.js
	$(NODE) tests/keypress.js
sequence:
	$(PYTHON) tools/demo_frames.py
check-bank: $(OUT)/atlas.json $(OUT)/watch.wasm
	$(NODE) tools/bank.js
parity: $(OUT)/compare wasm
	$(NODE) tests/parity.js
browser-test: $(OUT)/watch
	$(NODE) tests/progression.js
	$(NODE) tests/key_plan.js
	$(NODE) tests/years.js
	$(NODE) tests/readings.js
	$(NODE) tests/glass_letters.js
	$(NODE) tests/watch_notes.js
	$(NODE) tests/backup.js
	$(NODE) tests/inner_ink.js
	$(NODE) tests/inner.js
	$(NODE) tests/memory_map.js
	$(NODE) tests/house.js
	$(NODE) tests/gates.js
	$(NODE) tests/keeps.js
	$(NODE) tests/notes.js
	$(NODE) tests/engravings.js
	$(NODE) tests/gallery.js
	$(NODE) tests/world_frames.js
	$(NODE) tests/land.js
	$(NODE) tests/district.js
	$(NODE) tests/round_voice.js
	$(NODE) tests/voice_history.js
	$(NODE) tests/rounds.js
	$(NODE) tests/duty.js
	$(NODE) tests/city.js
	$(NODE) tests/paths.js
	$(NODE) tests/place_voice.js
	$(NODE) tests/tapes.js
	$(NODE) tests/tin_ink.js
	$(NODE) tests/mouse.js
	$(NODE) tests/sky.js
	$(NODE) tests/letters.js
	$(NODE) tests/cuts.js
	$(NODE) tests/life.js
	$(NODE) tests/chime.js
	$(NODE) tests/chimes.js
	$(NODE) tests/footsteps.js
	$(NODE) tests/mind.js
	$(NODE) tests/fork.js
	$(NODE) tests/hours.js
	$(NODE) tests/renderlife.js
	$(NODE) tests/weather.js
	$(NODE) tests/rotation.js
	$(NODE) tests/compact.js
	$(NODE) tests/strata.js
	$(NODE) tests/layers.js
	$(NODE) tests/offline.js
	$(NODE) tests/away.js
	$(NODE) tests/shell.js
	$(NODE) tests/tabs.js
	$(NODE) tests/words.js
	$(NODE) tests/night.js
	$(NODE) tests/threshold.js
	$(NODE) tests/address.js
	$(NODE) tests/ferry.js
	$(NODE) tests/table.js
	$(NODE) tests/prose.js

legacy:
	$(MAKE) -C legacy-core test

# Data is small. Always validate the text and re-read every packed row.
.PHONY: words
words: $(OUT)/decoder_test
	$(PYTHON) tools/wordbook.py
	$(PYTHON) tools/wordpack.py $(OUT)/corpus.tsv $(OUT)/wordbank
	$(OUT)/decoder_test $(OUT)/corpus.tsv $(OUT)/wordbank/words.bin

$(OUT)/decoder_test: words/decoder.c words/decoder.h tests/decoder.c | $(OUT)
	$(CC) $(CFLAGS) -Iwords words/decoder.c tests/decoder.c -o $@

clean:
	rm -f $(OUT)/wordbank/dictionary.tsv $(OUT)/wordbank/words.bin $(addprefix $(OUT)/,decoder_test words.json word-gates.json captions.h concordance.tsv corpus.tsv Kasandras-Word-Book.txt Kasandras-Dictionary.tsv)
	rm -f $(addprefix $(OUT)/,atlas.h atlas.json world_demo world_test geography_test years_test years_cap_test inner_test guards_test lategates_test house_test fabric_test rounds_test watershed_test story_test shift_test absence_test six_test address_test ferry_test table_test compact_test layers_test visits_test hours_test tin_test autonomy_test watch compare watch.wasm)

$(OUT)/compact_test: $(HEAD) $(SIM) tests/compact.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/compact.c -o $@

$(OUT)/layers_test: $(HEAD) $(SIM) tests/layers.c tests/window_captions.h
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/layers.c -o $@

$(OUT)/visits_test: $(HEAD) $(SIM) tests/visits.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/visits.c -o $@

$(OUT)/hours_test: $(HEAD) $(SIM) tests/hours.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/hours.c -o $@

$(OUT)/autonomy_test: $(HEAD) $(SIM) tests/autonomy.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/autonomy.c -o $@

$(OUT)/tin_test: $(HEAD) $(SIM) tests/tin.c
	$(CC) $(CFLAGS) $(INC) $(SIM) tests/tin.c -o $@
