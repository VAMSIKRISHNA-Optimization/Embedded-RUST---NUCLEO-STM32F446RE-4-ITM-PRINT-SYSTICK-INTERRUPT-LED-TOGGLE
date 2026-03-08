pub const GPIOA_BASE: u32  = 0x4002_0000;
pub const GPIOC_BASE: u32  = 0x4002_0800;


pub const GPIO_PIN_5:  u32  = 5;
pub const GPIO_PIN_13: u32  = 13;


pub const RCC_BASE:     u32  = 0x4002_3800;
pub const EXTI_BASE:    u32  = 0x4001_3C00;
pub const SYSCFG_BASE:  u32  = 0x4001_3800;

#[allow(non_camel_case_types)]
pub enum IRQn
{
    WWDG_IRQn       = 0,
    PVD_IRQn        = 1,
    TAMP_STAMP_IRQn = 2,
    RTC_WKUP_IRQn   = 3,
    FLASH_IRQn      = 4,
    RCC_IRQn        = 5,
    EXTI0_IRQn      = 6,
    EXTI1_IRQn      = 7,
    EXTI2_IRQn      = 8,
    EXTI3_IRQn      = 9,
    EXTI4_IRQn      = 10,
    EXTI9_5_IRQn    = 23,
    EXTI15_10_IRQn  = 40,
}

impl IRQn
{
    pub fn from_pin(pin: u32) -> Option<u32>
    {
        match pin 
        {
            0       => Some(IRQn::EXTI0_IRQn as u32), // EXTI line 0 is connected to pin 0 of all GPIO ports
            1       => Some(IRQn::EXTI1_IRQn as u32), // EXTI line 1 is connected to pin 1 of all GPIO ports
            2       => Some(IRQn::EXTI2_IRQn as u32), // EXTI line 2 is connected to pin 2 of all GPIO ports
            3       => Some(IRQn::EXTI3_IRQn as u32), // EXTI line 3 is connected to pin 3 of all GPIO ports
            4       => Some(IRQn::EXTI4_IRQn as u32), // EXTI line 4 is connected to pin 4 of all GPIO ports
            5..=9   => Some(IRQn::EXTI9_5_IRQn as u32), // EXTI lines 5 to 9 are connected to pins 5 to 9 of all GPIO ports
            10..=15 => Some(IRQn::EXTI15_10_IRQn as u32), // EXTI lines 10 to 15 are connected to pins 10 to 15 of all GPIO ports
            _       => None, // Invalid pin number for EXTI lines
        }
    }
}


