#include "mapv5.hpp"
#include <iostream>

namespace {
int move_cfg(float x, float y, float heading) {
    std::cout << "Move to (" << x << ", " << y << ") at " << heading << " degrees\n";
    return 1;
}
int set_lift(float lift) { std::cout << "Set lift to " << lift << "\n"; return 1; }
int spin_intake_fwd(float speed) { std::cout << "Spin intake forward at " << speed << "\n"; return 1; }
int spin_intake_rev(float speed) { std::cout << "Spin intake reverse at " << speed << "\n"; return 1; }
int stop_intake() { std::cout << "Stop intake\n"; return 1; }
int open_claw() { std::cout << "Open claw\n"; return 1; }
int close_claw() { std::cout << "Close claw\n"; return 1; }
int hold(float milliseconds) { std::cout << "Hold for " << milliseconds << " ms\n"; return 1; }
}

int main(void) {
    constexpr char script[] = "MOVE 10.0 20.0 90.0\n";
    CommandSet command_set = {};
    HardwareState hardware_state = {};
    Executor executor = {};
    
    if (!init_command_set(reinterpret_cast<const uint8_t*>(script), sizeof(script) - 1, &command_set)) {
        std::cerr << "Failed to initialize command set" << std::endl;
        return EXIT_FAILURE;
    }
    constexpr uint8_t executor_name[] = "Test Executor";
    if (!initialize_executor(&executor, &command_set, &hardware_state, executor_name)) {
        std::cerr << "Failed to initialize executor" << std::endl;
        return EXIT_FAILURE;
    }

    std::cout << "Starting executor..." << std::endl;

    executor_start(&executor);
    executor_cycle(&executor);
    executor_stop(&executor);

    // The mapper holds a pointer to the same state that the executor updates.
    hardware_functional_model mapper{};
    mapper.hardware_state = &hardware_state;
    mapper.move_cfg = move_cfg;
    mapper.set_lift = set_lift;
    mapper.spin_intake_fwd = spin_intake_fwd;
    mapper.spin_intake_rev = spin_intake_rev;
    mapper.stop_intake = stop_intake;
    mapper.open_claw = open_claw;
    mapper.close_claw = close_claw;
    mapper.hold = hold;

    if (!exec_hardware(mapper)) {
        std::cerr << "Hardware mapping failed" << std::endl;
        return EXIT_FAILURE;
    }
    std::cout << "Mapv5 task has been done." << std::endl;

    std::cout << hardware_state.x << std::endl;
    std::cout << hardware_state.y << std::endl;
    std::cout << hardware_state.heading << std::endl;
    std::cout << command_set.script_data << std::endl;
    std::cout << executor.name << std::endl;
    std::cout << executor.current_command_index << std::endl;
    std::cout << executor.command_set_length << std::endl;
    std::cout << executor.is_running << std::endl;
    return EXIT_SUCCESS;
}
