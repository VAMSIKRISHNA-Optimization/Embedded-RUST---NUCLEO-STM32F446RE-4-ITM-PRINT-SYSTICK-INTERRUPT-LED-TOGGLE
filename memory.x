/* Define Memmory Regions */
MEMORY 
{
    RAM (rwx)       : ORIGIN = 0x20000000, LENGTH = 128K  /* SRAM1 112 KB + SRAM2 16 KB*/
    FLASH (rx)      : ORIGIN = 0x08000000, LENGTH = 512K
    BKPSRAM (rwx)   : ORIGIN = 0x40024000, LENGTH = 4K    /* BackUp SRAM 4 KB */
}

/* Definitions */
_start_of_stack = ORIGIN(RAM) + LENGTH(RAM); /* Stack grows downwards, so we start at the end of RAM */
