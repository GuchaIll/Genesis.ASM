/// An input port is a stream of values consumed in order. `cursor` tracks how
/// many have been read; a read past the end returns `None` (exhausted), which is
/// how loops like `MOV M, [FOOD_INTAKE]` detect the end of the input stream.
#[derive(Clone, Default, Debug)]
pub struct InputPort {
    pub data: Vec<i8>,
    pub cursor: usize,
}

impl InputPort {
    pub fn new(data: Vec<i8>) -> Self {
        Self { data, cursor: 0 }
    }

    /// Consume and return the next value, or `None` if the stream is exhausted.
    pub fn read(&mut self) -> Option<i8> {
        let value = self.data.get(self.cursor).copied();
        if value.is_some() {
            self.cursor += 1;
        }
        value
    }
}

/// An output port collects the values written to it. The faith port (`0x20`) is
/// summed into the VM's faith accumulator; other named ports (`WASTE_OUTPUT`,
/// `REPORT_OUTPUT`, …) are sinks the contract inspects for success.
#[derive(Clone, Default, Debug)]
pub struct OutputPort {
    pub data: Vec<i8>,
}

impl OutputPort {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn write(&mut self, value: i8) {
        self.data.push(value);
    }
}
