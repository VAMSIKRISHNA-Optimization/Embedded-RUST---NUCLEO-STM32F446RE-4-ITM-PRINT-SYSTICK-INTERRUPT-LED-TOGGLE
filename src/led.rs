use crate::gpio::*;

pub fn led_INIT(port: u32, pin: u32)
{
    // 1. Enable the clock for the GPIO port 
    enable_gpio_clock(port);

    // 2. Configure the specified pin in output mode
    set_gpio_mode_output(port, pin);

    // 3. Set the output type to PUSH-PULL
    set_gpio_output_type_PUSHPULL(port, pin);

    // 4. Set the output speed (optional, depending on the application)

}

pub fn led_ON(port: u32, pin: u32)
{
    set_gpio_pin_state(port, pin, PinState::High);

}

pub fn led_OFF(port: u32, pin: u32)
{
    set_gpio_pin_state(port, pin, PinState::Low);
}

pub fn led_TOGGLE(port: u32, pin: u32)
{
    set_gpio_pin_state(port, pin, PinState::Toggle);
}