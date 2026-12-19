# UVM 1800.2 + Verilator build/run template
#
# Examples:
#   make smoke
#   make SRC="tb.sv env.sv" RTL="../../src/project.sv" TOP=tbench_top TEST=my_test run
SHELL := /bin/bash

UVM_HOME ?= $(HOME)/.local/share/uvm/uvm-1800.2-2020.3.2/src
TOP ?= tbench_top
TEST ?= hello_test
BUILD_DIR ?= build
VERILATOR ?= verilator

# SV sources compiled after uvm_pkg.sv (packages, interfaces, testbench).
# Design RTL can be passed separately via RTL=...; source order matters.
SRC ?= $(wildcard *.sv)
RTL ?=

VERILATOR_FLAGS ?= -Wno-fatal --binary -j 0 --timescale 1ns/1ps --top-module $(TOP)
UVM_FLAGS := +incdir+$(UVM_HOME) +define+UVM_NO_DPI +incdir+$(CURDIR)
UVM_SRC := $(UVM_HOME)/uvm_pkg.sv
SIM_BIN := $(BUILD_DIR)/V$(TOP)

.PHONY: all build run smoke clean

all: run

build:
	@test -f "$(UVM_SRC)" || { \
		echo "ERROR: UVM source not found: $(UVM_SRC)"; \
		echo "Set UVM_HOME or run: source verification/env.sh"; exit 1; }
	$(VERILATOR) $(VERILATOR_FLAGS) --Mdir $(BUILD_DIR) $(UVM_FLAGS) \
		$(UVM_SRC) $(RTL) $(SRC) -o V$(TOP)

run: build
	./$(SIM_BIN) +UVM_TESTNAME=$(TEST) $(EXTRA_ARGS)

smoke:
	$(MAKE) SRC=smoke/tb.sv TOP=tbench_top TEST=hello_test run

clean:
	rm -rf $(BUILD_DIR)
