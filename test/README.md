# Cocotb testbench for the CDISA Processor

This testbench uses [cocotb](https://docs.cocotb.org/en/stable/) to drive the DUT and check the outputs.
See the [Tiny Tapeout testing guide](https://tinytapeout.com/hdl/testing/) for more information.

## Environment setup

From the repository root:

```sh
source verification/env.sh   # activates .venv (cocotb 2.1.0, pytest) and sets UVM_HOME
```

UVM setup and usage are documented in [verification/README.md](../verification/README.md).

SystemVerilog is the default: `PROJECT_SOURCES` in [Makefile](Makefile) points to `src/project.sv`, and [tb.sv](tb.sv) instantiates `tt_um_cdisa`.

## How to run

To run the RTL simulation with Icarus Verilog (default):

```sh
make -B
```

To run with Verilator (writes an FST waveform to `tb.fst`):

```sh
make -B SIM=verilator
```

Check the results and view the waveform:

```sh
python -m cocotb_tools.check_results results.xml
gtkwave tb.fst
```

To run gatelevel simulation, first harden your project and copy `../runs/wokwi/results/final/verilog/gl/{your_module_name}.v` to `gate_level_netlist.v`.

Then run:

```sh
make -B GATES=yes
```

If you wish to save the waveform in VCD format instead of FST format, edit tb.sv to use `$dumpfile("tb.vcd");` and then run:

```sh
make -B FST=
```

This will generate `tb.vcd` instead of `tb.fst`.

## How to view the waveform file

Using GTKWave

```sh
gtkwave tb.fst tb.gtkw
```

Using Surfer

```sh
surfer tb.fst
```
