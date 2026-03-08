use cortex_m::peripheral;


pub fn itm_init(peripherals: &mut peripheral::Peripherals)
{
    unsafe
    {
        // Program the prescaler value for the baud rate of SWO (TPIU_ACPR)
        let prescalar_value: u32 = 7;
        peripherals.TPIU.acpr.write(prescalar_value); // Set prescaler for 1 MHz SWO baud rate (assuming 16 MHz core clock)

        // Enable TRCENA bit in the DEMCR [C1.6.5] (Debug Exception and Monitor Control) register to allow access to ITM and DWT
        peripherals.DCB.enable_trace(); // Set TRCENA bit

        // Enable required stimulus ports in the ITM [ITM_TER0-ITM_TER7] Stimulus Port Enable Register (ITM_STIMENA)
        peripherals.ITM.ter[0].write(0b01); // Enable stimulus port 0 (for ITM_SendChar)

        // Select the SWO pin protocol (NRZ or Manchester) in the TPIU_SPPR [C1.10.5] (Selected Pin Protocol Register)
        // peripherals.TPIU.sppr.write(0b01); // Select Manchester (UART) protocol for SWO pin

        // Write data to the ITM stimulus port (ITM_STIM0) to send it over SWO
        // Example: Send a character 'A' (ASCII 0x41) to the host debugger
        // peripherals.ITM.stim[0].write(0x41); // Send
    }


}

pub fn itm_print(peripherals: &mut cortex_m::peripheral::Peripherals, msg: &str)
{

    let itm_stim0 = &mut peripherals.ITM.stim[0];
    cortex_m::iprintln!(itm_stim0, "{}", msg);

}
