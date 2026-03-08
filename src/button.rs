use crate::gpio;
use crate::exti;
use crate::proc;
use crate::mcu;

enum ButtonStatus 
{
    Pressed,
    Released,
}


pub enum Trigger
{
    FallingEdge,
    RisingEdge,
}
pub enum Mode
{
    Input,
    Interrupt(Trigger),
}

pub fn button_INIT(port: u32, pin: u32, mode: Mode)
{
    // 1. Enable GPIO Clock for the button's port
    gpio::enable_gpio_clock(port);

    // 2. Configure the GPIO pin as input
    gpio::set_gpio_mode_input(port, pin);

    // 3. Configure the syscfg EXTI source for the button pin
    exti::gpio::configure_syscfg_exti_source(port, pin);

    // 4. Configure the GPIO pin based on the specified mode (input or interrupt)
    match mode
    {
        Mode::Input => 
        {
            // No additional configuration needed for input mode
        },
        Mode::Interrupt(trigger) => 
        {
            // Configure the GPIO pin for interrupt mode based on the trigger type
            match trigger
            {
                Trigger::FallingEdge => 
                {
                    // Configure for falling edge trigger
                    exti::gpio::set_edge(pin, exti::gpio::EdgeTrigger::Falling);
                }
                Trigger::RisingEdge => 
                {
                    // Configure for rising edge trigger
                    exti::gpio::set_edge(pin, exti::gpio::EdgeTrigger::Rising);
                }
            }
        },
    }

    // 5. Enable the EXTI line for the button pin if in interrupt mode
    if let Some(exti_line) = exti::ExtI_Line::from_pin(pin)
    {
        exti::enable_interrupt(exti_line, pin);
    }

    // 6. Enable the NVIC interrupt for the EXTI line if in interrupt mode
    if let Some(irq_number) = mcu::IRQn::from_pin(pin)
    {
        proc::enable_irq(irq_number);
    }
  
}

pub fn button_configure_interrupt(port: u32, pin: u32)
{

}

pub fn button_read_status(port: u32, pin: u32) -> ButtonStatus
{
    if gpio::get_gpio_pin_state(port, pin) 
    {
        ButtonStatus::Pressed
    } 
    else 
    {
        ButtonStatus::Released
    }
}

pub fn button_clear_interrupt(pin: u32)
{
    if let Some(exti_line) = exti::ExtI_Line::from_pin(pin)
    {
        exti::clear_pending_interrupt(exti_line, pin);
    }
}