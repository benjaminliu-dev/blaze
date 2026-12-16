#include <cstdarg>
#include <cstdint>
#include <cstdlib>
#include <ostream>
#include <new>

struct CommandSet {
  const uint8_t *operations[256];
  float operand0[256];
  float operand1[256];
  float operand2[256];
  const uint8_t *script_data;
  uintptr_t script_length;
};

struct HardwareState {
  float heading;
  float x;
  float y;
  bool claw_open;
  bool intake_dir;
  float intake_speed;
  float lift;
  float delay_remaining;
};

struct Executor {
  const CommandSet *command_set;
  HardwareState *hardware_state;
  uintptr_t current_command_index;
  uintptr_t command_set_length;
  bool is_running;
  const uint8_t *name;
};

extern "C" {

bool init_command_set(const uint8_t *script_data, uintptr_t script_length, CommandSet *cs);

bool initialize_executor(Executor *executor,
                         const CommandSet *command_set,
                         HardwareState *hardware_state,
                         const uint8_t *name);

void executor_cycle(Executor *executor);

void executor_start(Executor *executor);

void executor_stop(Executor *executor);

void executor_reset(Executor *executor);

}  // extern "C"
