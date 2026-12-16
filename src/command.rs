use crate::utils::bytes_to_str;

// OPERATION OPERAND0 OPERAND1...

/*
COMMANDS:
MOVE X Y HEADING (f32, f32, f32)
MOVE_VECTOR MAGNITUDE HEADING (f32, f32)
TURN HEADING (f32)
SET_LIFT_PCT PCT (f32)
INTAKE_SPIN_FORWARD VOLTAGE (f32)
INTAKE_SPIN_REVERSE VOLTAGE (f32)
STOP_INTAKE
CLAW_OPEN
CLAW_CLOSE
HOLD T_MS (f32)
*/

#[repr(C)]
pub struct CommandSet {
    pub operations: [*const u8; 256],
    pub operand0: [f32; 256],
    pub operand1: [f32; 256],
    pub operand2: [f32; 256],
    pub script_data: *const u8,
    pub script_length: usize,
}

impl CommandSet {
    pub fn new(script_data: *const u8, script_length: usize) -> CommandSet {
        CommandSet {
            operations: [core::ptr::null(); 256],
            operand0: [0.0; 256],
            operand1: [0.0; 256],
            operand2: [0.0; 256],
            script_data,
            script_length,
        }
    }

    pub fn parse(&mut self) {
        let mut index = 0;
        let Ok(script) = (bytes_to_str(self.script_data, self.script_length)) else {
            return;
        };

        for line in script.split('\n') {
            let mut parts = line.split_whitespace();
            let operation = match parts.next() {
                Some(operation) => operation,
                None => continue,
            };

            if index >= self.operations.len() {
                break;
            }

            self.operations[index] = operation.as_ptr();
            self.operand0[index] = parts
                .next()
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(0.0);
            self.operand1[index] = parts
                .next()
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(0.0);
            self.operand2[index] = parts
                .next()
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(0.0);

            index += 1;
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn init_command_set(script_data: *const u8, script_length: usize, cs: *mut CommandSet) -> bool {
    let Some(cs) = (unsafe { cs.as_mut() }) else {
        return false;
    };

    if script_data.is_null() {
        return false;
    } else {
        let Ok(_) = (unsafe { bytes_to_str(script_data, script_length) }) else {
            return false;
        };
        *cs = CommandSet::new(script_data, script_length);
        cs.parse();
        true
    }
}
