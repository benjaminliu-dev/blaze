use crate::command::CommandSet;
use crate::hardware::HardwareState;
use crate::utils::bytes_to_str;
use micromath::F32Ext;

fn operation_is(operation: *const u8, expected: &[u8]) -> bool {
    if operation.is_null() {
        return false;
    }
    let mut i = 0;
    while i < expected.len() {
        if unsafe { *operation.add(i) } != expected[i] {
            return false;
        }
        i += 1;
    }
    let next = unsafe { *operation.add(expected.len()) };
    next == 0 || next.is_ascii_whitespace()
}

#[repr(C)]
pub struct Executor<'a> {
    pub command_set: &'a CommandSet,
    pub hardware_state: &'a mut HardwareState,
    pub current_command_index: usize,
    pub command_set_length: usize,
    pub is_running: bool,
    pub name: *const u8,
}

impl<'a> Executor<'a> {
    pub fn new(command_set: &'a CommandSet, hardware_state: &'a mut HardwareState, name: *const u8) -> Executor<'a> {
        let mut i: u16 = 0;

        while i < 256 {
            if command_set.operations[i as usize].is_null() {
                break;
            }
            i += 1;
        }

        Executor {
            command_set: command_set,
            hardware_state,
            current_command_index: 0,
            command_set_length: command_set.script_length.clone() as usize,
            is_running: false,
            name,
        }
    }

    pub fn start(&mut self) {
        self.is_running = true;
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }

    pub fn reset(&mut self) {
        self.current_command_index = 0;
    }

    pub fn cycle(&mut self) {
        if !self.is_running {
            return;
        }

        if operation_is(self.command_set.operations[self.current_command_index], b"MOVE")
            && (!self.command_set.operand0.is_empty()
                && !self.command_set.operand1.is_empty()
                && !self.command_set.operand2.is_empty())
        {
            self.hardware_state.x = self.command_set.operand0[self.current_command_index];
            self.hardware_state.y = self.command_set.operand1[self.current_command_index];
            self.hardware_state.heading = self.command_set.operand2[self.current_command_index];
            self.current_command_index += 1;
        }

        if operation_is(self.command_set.operations[self.current_command_index], b"MOVE_VECTOR")
            && (!self.command_set.operand0.is_empty()
                && !self.command_set.operand1.is_empty())
        {
            let magnitude = self.command_set.operand0[self.current_command_index];
            let heading = self.command_set.operand1[self.current_command_index];

            self.hardware_state.x += magnitude * heading.cos();
            self.hardware_state.y += magnitude * heading.sin();
            self.current_command_index += 1;
        }

        if !self.command_set.operand0.is_empty() {
            if operation_is(self.command_set.operations[self.current_command_index], b"TURN") {
                self.hardware_state.heading = self.command_set.operand0[self.current_command_index];
                self.current_command_index += 1;
            } else if operation_is(self.command_set.operations[self.current_command_index], b"SET_LIFT_PCT") {
                self.hardware_state.lift = self.command_set.operand0[self.current_command_index];
                self.current_command_index += 1;
            } else if operation_is(self.command_set.operations[self.current_command_index], b"INTAKE_SPIN_FORWARD") {
                self.hardware_state.intake_dir = true;
                self.hardware_state.intake_speed = self.command_set.operand0[self.current_command_index];
                self.current_command_index += 1;
            } else if operation_is(self.command_set.operations[self.current_command_index], b"INTAKE_SPIN_REVERSE") {
                self.hardware_state.intake_dir = false;
                self.hardware_state.intake_speed = self.command_set.operand0[self.current_command_index];
                self.current_command_index += 1;
            } else if operation_is(self.command_set.operations[self.current_command_index], b"HOLD") {
                self.hardware_state.delay_remaining = self.command_set.operand0[self.current_command_index];
            }
        }

        if operation_is(self.command_set.operations[self.current_command_index], b"STOP_INTAKE") {
            self.hardware_state.intake_speed = 0.0;
            self.current_command_index += 1;
        }

        if operation_is(self.command_set.operations[self.current_command_index], b"CLAW_OPEN") {
            self.hardware_state.claw_open = true;
            self.current_command_index += 1;
        }

        if operation_is(self.command_set.operations[self.current_command_index], b"CLAW_CLOSE") {
            self.hardware_state.claw_open = false;
            self.current_command_index += 1;
        }

        if operation_is(self.command_set.operations[self.current_command_index], b"HOLD") {
            // Do nothing, just hold for the specified time
            self.current_command_index += 1;
        }

        if self.command_set.operations[self.current_command_index].is_null()
            || unsafe { *self.command_set.operations[self.current_command_index] == 0 }
        {
            self.is_running = false;
        }

    }
}

#[unsafe(no_mangle)]
pub extern "C" fn initialize_executor<'a>(executor: *mut Executor<'a>, command_set: &'a CommandSet, hardware_state: *mut HardwareState, name: *const u8) -> bool {
    if hardware_state.is_null() || name.is_null() {
        return false;
    }

    unsafe { *executor = Executor::new(command_set, &mut *hardware_state, name); true }
}

#[unsafe(no_mangle)]
pub extern "C" fn executor_cycle(executor: *mut Executor) {
    if let Some(exec) = unsafe { executor.as_mut() } {
        exec.cycle(); // Now calls Executor::cycle(&mut self)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn executor_start(executor: *mut Executor) {
    if let Some(exec) = unsafe { executor.as_mut() } {
        exec.start(); // Now calls Executor::start(&mut self)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn executor_stop(executor: *mut Executor) {
    if let Some(exec) = unsafe { executor.as_mut() } {
        exec.stop();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn executor_reset(executor: *mut Executor) {
    if let Some(exec) = unsafe { executor.as_mut() } {
        exec.reset();
    }
}

