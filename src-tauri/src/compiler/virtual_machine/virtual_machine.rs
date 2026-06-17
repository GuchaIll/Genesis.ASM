
use std::collections::HashMap;
use wgpu::core::command::TransferError::MissingTextureUsage;

use crate::compiler::contract::contract::Contract;
use crate::compiler::virtual_machine::port::{InputPort, OutputPort};
use crate::compiler::virtual_machine::seeded_rng::SeededRng;



const PC_MASK : u16 = 0x3FFF; //14 bits

#[allow(non_snake_case)] // register fields (HM, E, T, P, F, MU, PC) mirror ISA names
pub struct VirtualMachine {
    mech_registers : [i8; 4], //M0 - M3
    bio_registers : [i8; 4], //B0 - B3
    HM: i8, //Humor Meter
    E: i8, //Energy register 
    T: i8, //Test register
    P: i8, //pain flag
    F: i8, //fatigue flag
    MU: i8, //mutation flag
    PC: u16, //Program Counter
    mech_ram : [i8; 256], //Mechanical RAM
    bio_ram : [i8; 256], //Biological RAM'
    return_address_stack : [u16; 256], //Return address stack
    sp: usize,
    cycle_counter : u64,
    faith_accum : i64, //sum writes to port 0x20

    input_ports : HashMap<u16, InputPort>, // inputs: each port is a stream with a consume cursor
    output_ports : HashMap<u16, OutputPort>, //outputs: each port collects/handles writes (0x20 feeds faith_accum)

    contract: Contract,
    seed: u64,
    rng: SeededRng,

}   


impl VirtualMachine {
    pub fn new(contract: &Contract, seed: u64) -> Self {
        let mut vm = Self {
            mech_registers: [0; 4],
            bio_registers: [0; 4],
            HM: 0,
            E: 0,
            T: 0,
            P: 0,
            F: 0,
            MU: 0,
            PC: 0,
            mech_ram: [0; 256],
            bio_ram: [0; 256],
            return_address_stack: [0; 256],
            sp: 0,
            cycle_counter: 0,
            faith_accum: 0,
            input_ports: HashMap::new(),
            output_ports: HashMap::new(),
            contract: contract.clone(),
            seed,
            rng: SeededRng::new(seed),
        };

        vm.apply_initial_state();
        vm
    }


    fn set_pc(&mut self, address: u16)
    {
        self.PC = address & PC_MASK;
    }

    fn advance_pc(&mut self, len: u16)
    {
        self.set_pc(self.PC.wrapping_add(len));
    }


    pub fn run(&mut self) {
        //run the virtual machine with defined instructions
        while (true)
        {
            
        }
    }

    pub fn apply_initial_state(&mut self) {
        //apply the initial state of the virtual machine
       self.E = self.contract.energy_budget;
       self.input_ports = self.contract.input_preloads.clone();
       self.output_ports.clear();
       self.rng = SeededRng::new(self.seed);
    }


    pub fn reset(&mut self) {
        //reset the virtual machine to initial state
        self.mech_registers = [0; 4];
        self.bio_registers = [0; 4];
        self.HM = 0; self.T = 0; self.P = 0; self.F = 0; self.MU = 0;
        self.PC = 0; self.sp = 0;
        self.mech_ram = [0; 256];
        self.bio_ram = [0; 256];
     
        self.cycle_counter = 0;
        self.faith_accum = 0;
        self.apply_initial_state();
    }

    pub fn step(&mut self) {
        //run one instruction
        
    }

    pub fn save_snapshot(&self) {
        //save the current state of the virtual machine

    }

}

