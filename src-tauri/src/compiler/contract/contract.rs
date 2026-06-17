use std::collections::HashMap;

use crate::compiler::virtual_machine::port::InputPort;

/// A puzzle definition: what the VM starts with and what it must achieve.
/// `input_preloads` is keyed by *resolved port address* (the assembler turns
/// `[FOOD_INTAKE]` into an address); each entry is a stream the VM consumes.
#[derive(Clone, Default, Debug)]
pub struct Contract {
    pub name: String,
    pub level: i16,
    pub phase: i16,
    pub description: String,
    pub code: String,

    // initial state handed to the VM
    pub energy_budget: i8,
    pub max_clock_cycles: u32,

    // success requirements (checked at adjudication)
    pub min_energy_required: Option<i16>,
    pub min_clock_cycles_required: Option<i16>,

    // input ports pre-loaded by the contract, keyed by resolved address
    pub input_preloads: HashMap<u16, InputPort>,
}

impl Contract {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: String,
        level: i16,
        phase: i16,
        description: String,
        code: String,
        energy_budget: i8,
        max_clock_cycles: u32,
        min_energy_required: Option<i16>,
        min_clock_cycles_required: Option<i16>,
        input_preloads: HashMap<u16, InputPort>,
    ) -> Self {
        Self {
            name,
            level,
            phase,
            description,
            code,
            energy_budget,
            max_clock_cycles,
            min_energy_required,
            min_clock_cycles_required,
            input_preloads,
        }
    }

    pub fn input_preloads(&self) -> &HashMap<u16, InputPort> {
        &self.input_preloads
    }
}
