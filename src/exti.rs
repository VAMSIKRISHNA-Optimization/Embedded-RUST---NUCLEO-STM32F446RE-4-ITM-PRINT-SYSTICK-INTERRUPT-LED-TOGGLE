use crate::mcu::*;
use crate::reg::*;


pub mod gpio
{
    use crate::reg;

    use super::*; // Import the parent module's items
    pub enum EdgeTrigger
    {
        Rising,
        Falling,
    }

    pub fn set_edge(pin: u32, edge: EdgeTrigger)
    {
        let exti_rtsr_addr = (EXTI_BASE + 0x08) as *mut u32; // Rising Trigger Selection Register
        let exti_ftsr_addr = (EXTI_BASE + 0x0C) as *mut u32; // Falling Trigger Selection Register
        // Configure the EXTI line for the specified pin and trigger type
        match edge 
        {
            EdgeTrigger::Falling => 
            {
                // Configure for falling edge trigger
                reg_set_bit(exti_ftsr_addr, pin, true);


            },
            EdgeTrigger::Rising => 
            {
                // Configure for rising edge trigger
                reg_set_bit(exti_rtsr_addr, pin, true);
            },
        }
    }

    pub fn configure_syscfg_exti_source(port: u32, pin: u32)
    {
        // Implementation for configuring SYS_CFG EXTI source
        let reg_offset   = (pin / 4) * 4;   // Each EXTICR register configures 4 pins
        let bit_position = (pin % 4) * 4;   // Each pin is configured using 4 bits
        let syscfg_exticr_addr = (SYSCFG_BASE + 0x08 + reg_offset) as *mut u32; // Calculate the address of the appropriate EXTICR register
        
        let rcc_apb2enr_addr = (RCC_BASE + 0x44) as *mut u32; 
        reg_set_bit(rcc_apb2enr_addr, 14, true);

        match port 
        {
            GPIOA_BASE => reg_set_bits(syscfg_exticr_addr, 0b0000, bit_position, 4), // Configure for GPIOA
            GPIOC_BASE => reg_set_bits(syscfg_exticr_addr, 0b0010, bit_position, 4), // Configure for GPIOC
            _ => panic!("Unsupported GPIO port!"),
        }
    }

}

pub enum ExtI_Line
{
    Line0 = 0,
    Line1 = 1,
    Line2 = 2,
    Line3 = 3,
    Line4 = 4,
    Line5 = 5,
    Line6 = 6,
    Line7 = 7,
    Line8 = 8,
    Line9 = 9,
    Line10_15 = 10,

    Line16 = 16, // EXTI line 16 is connected to the PVD output
    Line17 = 17, // EXTI line 17 is connected to the RTC alarm event
    Line18 = 18, // EXTI line 18 is connected to the USB OTG FS wakeup event
    Line19 = 19, // EXTI line 19 is connected to the Ethernet wakeup event
    Line20 = 20, // EXTI line 20 is connected to the USB OTG HS wakeup event
    Line21 = 21, // EXTI line 21 is connected to the RTC Tamper and TimeStamp events
    Line22 = 22, // EXTI line 22 is connected to the RTC Wakeup event
}

impl ExtI_Line
{
    pub fn from_pin(pin: u32) -> Option<ExtI_Line>
    {
        match pin 
        {
            0 => Some(ExtI_Line::Line0), // EXTI line 0 is connected to pin 0 of all GPIO ports
            1 => Some(ExtI_Line::Line1), // EXTI line 1 is connected to pin 1 of all GPIO ports
            2 => Some(ExtI_Line::Line2), // EXTI line 2 is connected to pin 2 of all GPIO ports
            3 => Some(ExtI_Line::Line3), // EXTI line 3 is connected to pin 3 of all GPIO ports
            4 => Some(ExtI_Line::Line4), // EXTI line 4 is connected to pin 4 of all GPIO ports
            5 => Some(ExtI_Line::Line5), // EXTI line 5 is connected to pin 5 of all GPIO ports
            6 => Some(ExtI_Line::Line6), // EXTI line 6 is connected to pin 6 of all GPIO ports
            7 => Some(ExtI_Line::Line7), // EXTI line 7 is connected to pin 7 of all GPIO ports
            8 => Some(ExtI_Line::Line8), // EXTI line 8 is connected to pin 8 of all GPIO ports
            9 => Some(ExtI_Line::Line9), // EXTI line 9 is connected to pin 9 of all GPIO ports
            10 => Some(ExtI_Line::Line10_15), // EXTI lines 10 to 15 are connected to pins 10 to 15 of all GPIO ports
            11 => Some(ExtI_Line::Line10_15),   
            12 => Some(ExtI_Line::Line10_15), 
            13 => Some(ExtI_Line::Line10_15),
            14 => Some(ExtI_Line::Line10_15),
            15 => Some(ExtI_Line::Line10_15),

            16 => Some(ExtI_Line::Line16), // EXTI line 16 is connected to the PVD output
            17 => Some(ExtI_Line::Line17), // EXTI line 17 is connected to the RTC alarm event
            18 => Some(ExtI_Line::Line18), // EXTI line 18 is connected to the USB OTG FS wakeup event
            19 => Some(ExtI_Line::Line19), // EXTI line 19 is connected to the Ethernet wakeup event
            20 => Some(ExtI_Line::Line20), // EXTI line 20 is connected to the USB OTG HS wakeup event
            21 => Some(ExtI_Line::Line21), // EXTI line 21 is connected to the RTC Tamper and TimeStamp events
            22 => Some(ExtI_Line::Line22), // EXTI line 22 is connected to the RTC Wakeup event
            
            _ => None, // Invalid pin number
        }
    } 
}

pub fn enable_interrupt(exti_line:ExtI_Line, pin: u32)
{
    let exti_imr_addr = (EXTI_BASE + 0x00) as *mut u32; // Interrupt Mask Register

    // let line = exti_line as u32; // Convert the ExtI_Line enum variant to its corresponding u32 value

    reg_set_bit(exti_imr_addr, pin, true); // Enable the EXTI line for the specified pin
}   

pub fn disable_interrupt(exti_line:ExtI_Line, pin: u32)
{
    let exti_imr_addr = (EXTI_BASE + 0x00) as *mut u32; // Interrupt Mask Register

    // let line = exti_line as u32; // Convert the ExtI_Line enum variant to its corresponding u32 value
    
    reg_set_bit(exti_imr_addr, pin, false); // Disable the EXTI line for the specified pin
}

pub fn clear_pending_interrupt(exti_line:ExtI_Line, pin: u32)
{
    let exti_pr_addr = (EXTI_BASE + 0x14) as *mut u32; // Pending Register

    // let line = exti_line as u32; // Convert the ExtI_Line enum variant to its corresponding u32 value
    
    reg_set_bit(exti_pr_addr, pin, true); // Clear the pending bit for the specified EXTI line
}