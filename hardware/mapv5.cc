#include "mapv5.hpp"


int exec_hardware(hardware_functional_model model) {
    if (model.hardware_state == nullptr) return 0;
    model.move_cfg(model.hardware_state->x, model.hardware_state->y, model.hardware_state->heading);
    model.set_lift(model.hardware_state->lift);
    if (model.hardware_state->intake_speed == 0)
        model.stop_intake();
    else if (model.hardware_state->intake_dir)
        model.spin_intake_fwd(model.hardware_state->intake_speed);
    else 
        model.spin_intake_rev(model.hardware_state->intake_speed);
    if (model.hardware_state->claw_open)
        model.open_claw();
    else
        model.close_claw();
    model.hold(model.hardware_state->delay_remaining);
    return 1;
}
