# The story engine prototype (save/notes/council/story_engine_chip.md).
#
#   make            codec tables, both banks, the host tool, the Cortex-M4 objects and their sizes
#   make run        the scripted moments on the sample bank      -> build/sample_run.txt
#   make big        5,000 random moments on the full-size bank   -> build/big_run.json
#   make pages      three screens drawn with core/font.c         -> build/page_*.pbm (and .png if PIL is there)
#   make count      instruction counts in the Unicorn emulator   -> build/m4_Os.json, build/m4_O2.json, build/m4_page.json
#                   (needs a Python with the unicorn package: make count UC=/path/to/python)
#   make clean
#
# Only pack.py and the counts need Python; the engine is plain C99 with no library.

CC      ?= cc
PY      ?= python3
UC      ?= /tmp/claude-0/s/733830108564/scratchpad/venv_uc/bin/python
B       := build
CORE    := ../../core
CFLAGS  := -std=c11 -O2 -Wall -Wextra -I. -I$(B)
M4      := --target=thumbv7em-none-eabi -mcpu=cortex-m4 -mthumb -mfloat-abi=soft -ffreestanding -fno-builtin \
           -nostdlib -std=c11 -Wall -Wextra -ffunction-sections -fdata-sections -I. -I$(B) -I$(CORE)
CHIP    := engine.c codec.c

.PHONY: all run big pages count sizes clean
all: $(B)/story_host sizes

$(B)/codec_tables.c $(B)/codec.json: pack.py sample.txt
	@mkdir -p $(B)
	$(PY) -I pack.py codec $(B) > $(B)/codec_info.json

$(B)/bank.bin $(B)/bank_names.h: $(B)/codec.json sample.txt
	$(PY) -I pack.py sample $(B) > $(B)/bank_sample.json

$(B)/bank_big.bin: $(B)/codec.json
	$(PY) -I pack.py big $(B) 1 > $(B)/bank_big.json

$(B)/story_host: host_main.c page.c $(CHIP) story.h bank.h $(B)/codec_tables.c $(B)/bank_names.h
	$(CC) $(CFLAGS) -o $@ host_main.c page.c $(CHIP) $(B)/codec_tables.c $(CORE)/font.c $(CORE)/draw.c

$(B)/m4/%.Os.o: %.c story.h bank.h $(B)/codec_tables.c
	@mkdir -p $(B)/m4
	clang $(M4) -Os -c $< -o $@
$(B)/m4/%.O2.o: %.c story.h bank.h $(B)/codec_tables.c
	@mkdir -p $(B)/m4
	clang $(M4) -O2 -c $< -o $@
$(B)/m4/codec_tables.%.o: $(B)/codec_tables.c
	@mkdir -p $(B)/m4
	clang $(M4) -$* -c $< -o $@
$(B)/m4/m4_page.Os.o: m4_main.c story.h bank.h
	clang $(M4) -Os -DST_PAGE_DRAW -c $< -o $@
$(B)/m4/font.Os.o: $(CORE)/font.c
	clang $(M4) -Os -c $< -o $@
$(B)/m4/draw.Os.o: $(CORE)/draw.c
	clang $(M4) -Os -c $< -o $@

$(B)/m4/story_m4.%.elf: $(B)/m4/engine.%.o $(B)/m4/codec.%.o $(B)/m4/codec_tables.%.o $(B)/m4/m4_main.%.o m4.ld
	ld.lld -T m4.ld --entry=m4_init -u m4_one --gc-sections -o $@ $(filter %.o,$^)
$(B)/m4/story_page.Os.elf: $(B)/m4/engine.Os.o $(B)/m4/codec.Os.o $(B)/m4/codec_tables.Os.o $(B)/m4/m4_page.Os.o \
                           $(B)/m4/page.Os.o $(B)/m4/font.Os.o $(B)/m4/draw.Os.o m4.ld
	ld.lld -T m4.ld --entry=m4_init -u m4_one -u m4_page_engine -u m4_page_draw --gc-sections -o $@ $(filter %.o,$^)

sizes: $(B)/m4/engine.Os.o $(B)/m4/codec.Os.o $(B)/m4/codec_tables.Os.o $(B)/m4/engine.O2.o $(B)/m4/codec.O2.o \
       $(B)/m4/page.Os.o $(B)/m4/story_m4.Os.elf $(B)/m4/story_m4.O2.elf
	llvm-size -A $(B)/m4/engine.Os.o $(B)/m4/codec.Os.o $(B)/m4/codec_tables.Os.o $(B)/m4/page.Os.o \
	    $(B)/m4/engine.O2.o $(B)/m4/codec.O2.o > $(B)/m4_sizes.txt
	llvm-size $(B)/m4/story_m4.Os.elf $(B)/m4/story_m4.O2.elf >> $(B)/m4_sizes.txt

run: $(B)/story_host $(B)/bank.bin
	./$(B)/story_host sample $(B)/bank.bin > $(B)/sample_run.txt
big: $(B)/story_host $(B)/bank_big.bin
	./$(B)/story_host big $(B)/bank_big.bin 5000 > $(B)/big_run.json
pages: $(B)/story_host $(B)/bank.bin
	./$(B)/story_host page $(B)/bank.bin $(B)/page
	-$(PY) -I -c "from PIL import Image; [Image.open('$(B)/page_%s.pbm' % n).convert('L').save('$(B)/page_%s.png' % n) for n in ('subtitle', 'print', 'hand')]"
count: $(B)/m4/story_m4.Os.elf $(B)/m4/story_m4.O2.elf $(B)/m4/story_page.Os.elf $(B)/bank_big.bin $(B)/bank.bin
	$(UC) m4_run.py $(B)/m4/story_m4.Os.elf $(B)/bank_big.bin 1000 > $(B)/m4_Os.json
	$(UC) m4_run.py $(B)/m4/story_m4.O2.elf $(B)/bank_big.bin 1000 > $(B)/m4_O2.json
	$(UC) m4_run.py $(B)/m4/story_m4.Os.elf $(B)/bank_big.bin 200 --sp > $(B)/m4_stack.json
	$(UC) m4_run.py $(B)/m4/story_page.Os.elf $(B)/bank.bin 1 --page > $(B)/m4_page.json

clean:
	rm -rf $(B)
