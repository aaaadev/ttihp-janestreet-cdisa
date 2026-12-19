`timescale 1ns/1ps

import uvm_pkg::*;
`include "uvm_macros.svh"

class hello_test extends uvm_test;
  `uvm_component_utils(hello_test)

  function new(string name = "hello_test", uvm_component parent = null);
    super.new(name, parent);
  endfunction

  virtual task run_phase(uvm_phase phase);
    phase.raise_objection(this);
    `uvm_info("SMOKE", "UVM environment is working", UVM_LOW)
    #10ns;
    phase.drop_objection(this);
  endtask
endclass

module tbench_top;
  initial run_test();
endmodule
