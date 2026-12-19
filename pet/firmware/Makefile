# Host build of the firmware core: unit tests and the simulator. The board build (arm-none-eabi-gcc,
# STM32U073) reuses core/ unchanged with a board/ folder for the drivers.
CC ?= gcc
CFLAGS ?= -std=c11 -O2 -Wall -Wextra -Wshadow -Wconversion -Wno-sign-conversion -Werror -D_DEFAULT_SOURCE
CORE := core/fb.c core/energy.c core/input.c core/brain.c core/words.c core/scene.c core/pet.c
OUT ?= build

all: test sim

$(OUT):
	mkdir -p $(OUT)

$(OUT)/test_core: $(CORE) tests/test_core.c core/*.h | $(OUT)
	$(CC) $(CFLAGS) -o $@ $(CORE) tests/test_core.c

$(OUT)/sim: $(CORE) sim/sim.c core/*.h | $(OUT)
	$(CC) $(CFLAGS) -Wno-conversion -o $@ $(CORE) sim/sim.c -lm

test: $(OUT)/test_core
	./$(OUT)/test_core

sim: $(OUT)/sim
	rm -rf $(OUT)/sim_out && mkdir -p $(OUT)/sim_out && ./$(OUT)/sim $(OUT)/sim_out 5

clean:
	rm -rf $(OUT)

.PHONY: all test sim clean
