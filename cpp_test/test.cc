#include "./blaze-bindings.hpp"
#include <iostream>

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
