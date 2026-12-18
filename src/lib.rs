#![no_std]

pub mod command;
pub mod executor;
pub mod hardware;
pub mod utils;

#[cfg(test)]
mod tests {
    use crate::{command::{CommandSet, init_command_set}, executor::{executor_cycle, executor_start, initialize_executor}};

use super::*;

    #[test]
    fn test_executor() {
        let mut command_set = command::CommandSet::new("MOVE 10.0 20.0 90.0\n".as_ptr(), "MOVE 10.0 20.0 90.0\n".len());
        command_set.parse();
        let mut hardware_state = hardware::HardwareState {
            heading: 0.0,
            x: 0.0,
            y: 0.0,
            claw_open: false,
            intake_dir: true,
            intake_speed: 0.0,
            lift: 0.0,
            delay_remaining: 0.0,
        };
        let mut executor = executor::Executor::new(&command_set, &mut hardware_state, "Test Executor".as_ptr());

        executor.start();
        executor.cycle();

        assert_eq!(executor.hardware_state.x, 10.0);
        assert_eq!(executor.hardware_state.y, 20.0);
    }

    #[test]
    fn test_cbindgen_functions() {
        let mut hardware_state = hardware::HardwareState {
            heading: 0.0,
            x: 0.0,
            y: 0.0,
            claw_open: false,
            intake_dir: true,
            intake_speed: 0.0,
            lift: 0.0,
            delay_remaining: 0.0,
        };

        let mut command_set: CommandSet = {
            CommandSet {
                operations: ["".as_ptr(); 256],
                operand0: [0.0; 256],
                operand1: [0.0; 256],
                operand2: [0.0; 256],
                script_data: "".as_ptr(),
                script_length: 0,
            }
        };

        let script = "MOVE 10.0 20.0 90.0\n";
        init_command_set(script.as_ptr(), script.len(), &mut command_set);

        let mut executor: executor::Executor = {
            executor::Executor {
                command_set: &command_set,
                hardware_state: &mut hardware::HardwareState {
                    heading: 0.0,
                    x: 0.0,
                    y: 0.0,
                    claw_open: false,
                    intake_dir: true,
                    intake_speed: 0.0,
                    lift: 0.0,
                    delay_remaining: 0.0,
                },
                current_command_index: 0,
                command_set_length: command_set.script_length.clone() as usize,
                is_running: false,
                name: "Test Executor".as_ptr(),
            }
        };

        initialize_executor(&mut executor, &command_set, &mut hardware_state, "Test Executor".as_ptr());
        executor_start(&mut executor);
        executor_cycle(&mut executor);

        assert_eq!(executor.hardware_state.x, 10.0);
        assert_eq!(executor.hardware_state.y, 20.0);
        assert_eq!(executor.hardware_state.heading, 90.0);
    }

}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
