use crate::reg;

// Define the address of the NVIC ISER (Interrupt Set-Enable Register) for enabling interrupts
const NVIC_BASE: u32 = 0xE000_E100;

pub const NVIC_ISER_BASE: u32 = NVIC_BASE + 0x00;
pub const NVIC_ICER_BASE: u32 = NVIC_BASE + 0x80;

// Enable the IRQ for the given IRQ number
pub fn enable_irq(irq_number: u32)
{
    let register_offset  = (irq_number / 32) * 4;   // Each ISER register is 32 bits wide
    let bit_position     = irq_number % 32;         // Calculate the bit position within the register
    let iser_addr        = (NVIC_ISER_BASE + register_offset) as *mut u32; // Calculate the address of the appropriate ISER register

    reg::reg_set_bit(iser_addr, bit_position, true); // Set the bit to enable the interrupt
}

// Disable the IRQ for the given IRQ number
pub fn disable_irq(irq_number: u32)
{
    let register_offset  = (irq_number / 32) * 4;   // Each ISER register is 32 bits wide
    let bit_position     = irq_number % 32;         // Calculate the bit position within the register
    let icer_addr        = (NVIC_ICER_BASE + register_offset) as *mut u32; // Calculate the address of the appropriate ICER register

    reg::reg_set_bit(icer_addr, bit_position, true); // Set the bit to disable the interrupt
}
