#include "listeners.hpp"

#include "dispatch.hpp"
#include "sdk/user_cmd.hpp"

namespace source2rust
{

KHook::Return<void*> ListenerHooks::ProcessUsercmds(CEntityInstance* controller, CUserCmd* commands, int count, bool paused, float margin)
{
    if (!s2r_listener_count(LISTENER_ON_PROCESS_USERCMDS))
        return {KHook::Action::Ignore};

    ListenerCollector listeners(LISTENER_ON_PROCESS_USERCMDS);
    const int32_t slot = controller->GetRefEHandle().GetEntryIndex() - 1;
    for (int i = 0; i < count; ++i)
    {
        auto& command = commands[i].cmd;
        if (!command.has_base())
            continue;

        const auto& base = command.base();
        S2RUserCmd data{};

        data.command_number = base.legacy_command_number();
        data.client_tick = base.client_tick();
        data.prediction_offset_ticks_x256 = base.prediction_offset_ticks_x256();
        data.forward_move = base.forwardmove();
        data.left_move = base.leftmove();
        data.up_move = base.upmove();
        data.impulse = base.impulse();
        data.weapon_select = base.weaponselect();
        data.random_seed = base.random_seed();
        data.mouse_dx = base.mousedx();
        data.mouse_dy = base.mousedy();
        data.pawn_handle = base.pawn_entity_handle();
        data.consumed_server_angle_changes = base.consumed_server_angle_changes();
        data.flags = base.cmd_flags();
        data.buttons[0] = base.buttons_pb().buttonstate1();
        data.buttons[1] = base.buttons_pb().buttonstate2();
        data.buttons[2] = base.buttons_pb().buttonstate3();
        data.view_angles[0] = base.viewangles().x();
        data.view_angles[1] = base.viewangles().y();
        data.view_angles[2] = base.viewangles().z();
        data.attack1_history_index = command.attack1_start_history_index();
        data.attack2_history_index = command.attack2_start_history_index();
        data.left_hand_desired = command.left_hand_desired();

        const auto original = data;
        for (std::size_t j = 0; j < listeners.total; ++j)
        {
            ActivePluginScope scope(listeners.owners[j]);
            reinterpret_cast<void (*)(int32_t, S2RUserCmd*, bool, float)>(listeners.callbacks[j])(slot, &data, paused, margin);
        }

        if (data.command_number != original.command_number)
            command.mutable_base()->set_legacy_command_number(data.command_number);
        if (data.client_tick != original.client_tick)
            command.mutable_base()->set_client_tick(data.client_tick);
        if (data.prediction_offset_ticks_x256 != original.prediction_offset_ticks_x256)
            command.mutable_base()->set_prediction_offset_ticks_x256(data.prediction_offset_ticks_x256);
        if (data.forward_move != original.forward_move)
            command.mutable_base()->set_forwardmove(data.forward_move);
        if (data.left_move != original.left_move)
            command.mutable_base()->set_leftmove(data.left_move);
        if (data.up_move != original.up_move)
            command.mutable_base()->set_upmove(data.up_move);
        if (data.impulse != original.impulse)
            command.mutable_base()->set_impulse(data.impulse);
        if (data.weapon_select != original.weapon_select)
            command.mutable_base()->set_weaponselect(data.weapon_select);
        if (data.random_seed != original.random_seed)
            command.mutable_base()->set_random_seed(data.random_seed);
        if (data.mouse_dx != original.mouse_dx)
            command.mutable_base()->set_mousedx(data.mouse_dx);
        if (data.mouse_dy != original.mouse_dy)
            command.mutable_base()->set_mousedy(data.mouse_dy);
        if (data.pawn_handle != original.pawn_handle)
            command.mutable_base()->set_pawn_entity_handle(data.pawn_handle);
        if (data.consumed_server_angle_changes != original.consumed_server_angle_changes)
            command.mutable_base()->set_consumed_server_angle_changes(data.consumed_server_angle_changes);
        if (data.flags != original.flags)
            command.mutable_base()->set_cmd_flags(data.flags);
        if (data.buttons[0] != original.buttons[0])
            command.mutable_base()->mutable_buttons_pb()->set_buttonstate1(data.buttons[0]);
        if (data.buttons[1] != original.buttons[1])
            command.mutable_base()->mutable_buttons_pb()->set_buttonstate2(data.buttons[1]);
        if (data.buttons[2] != original.buttons[2])
            command.mutable_base()->mutable_buttons_pb()->set_buttonstate3(data.buttons[2]);
        if (data.view_angles[0] != original.view_angles[0])
            command.mutable_base()->mutable_viewangles()->set_x(data.view_angles[0]);
        if (data.view_angles[1] != original.view_angles[1])
            command.mutable_base()->mutable_viewangles()->set_y(data.view_angles[1]);
        if (data.view_angles[2] != original.view_angles[2])
            command.mutable_base()->mutable_viewangles()->set_z(data.view_angles[2]);
        if (data.attack1_history_index != original.attack1_history_index)
            command.set_attack1_start_history_index(data.attack1_history_index);
        if (data.attack2_history_index != original.attack2_history_index)
            command.set_attack2_start_history_index(data.attack2_history_index);
        if (data.left_hand_desired != original.left_hand_desired)
            command.set_left_hand_desired(data.left_hand_desired);
    }

    return {KHook::Action::Ignore};
}

}  // namespace source2rust
