# Verification Environment (UVM + Cocotb)

## Installed tools

| Tool | Version | Purpose |
| --- | --- | --- |
| Verilator | 5.046 | UVM simulation and Cocotb (`SIM=verilator`) |
| Icarus Verilog | 13.0 | Cocotb (`SIM=icarus`, default) |
| GTKWave | 3.3.128 | Waveform viewer (`gtkwave tb.fst`) |
| Python venv | 3.12 | `.venv` with Cocotb 2.1.0 and pytest 8.4.2 |
| UVM | 1800.2-2020.3.2 | `~/.local/share/uvm/uvm-1800.2-2020.3.2/src` |

## Shell setup

```bash
source verification/env.sh    # activates .venv and exports UVM_HOME
```

## Cocotb

```bash
cd test
make clean && make                 # Icarus Verilog (default)
make clean && make SIM=verilator   # Verilator, FST waveform in tb.fst
python -m cocotb_tools.check_results results.xml
```

## UVM (Verilator)

The UVM library is compiled with `+define+UVM_NO_DPI`; UVM's `NO_DPI_USED`
and `NO_VISIT_CHECK` warnings are expected with this configuration.

```bash
make -C verification/uvm smoke

# Custom testbench:
make -C verification/uvm \
  SRC="tb.sv env.sv" \
  RTL="../../src/project.sv" \
  TOP=tbench_top \
  TEST=my_test \
  run
```

`verification/uvm/Makefile` compiles `$(UVM_HOME)/uvm_pkg.sv` followed by
`$(RTL)` and `$(SRC)`, builds `verification/uvm/build/V$(TOP)`, and runs it
with `+UVM_TESTNAME=$(TEST)`. Override `VERILATOR_FLAGS` or `EXTRA_ARGS`
as needed. Use `make -C verification/uvm clean` to remove build output.
