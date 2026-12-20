#include "blaze-bindings.hpp"

// Yes, write your own functions. I don't know the code inside out.
struct hardware_functional_model {
    HardwareState* hardware_state;
    int (*move_cfg)(float, float, float);
    int (*set_lift)(float);
    int (*spin_intake_fwd)(float);
    int (*spin_intake_rev)(float);
    int (*stop_intake)(void);
    int (*open_claw)(void);
    int (*close_claw)(void);
    int (*hold)(float);
};


int exec_hardware(hardware_functional_model model);
