/* vita-elf-create appends the module's SCE data after the end of the code segment and fails
   ("segment 1 overlaps") when the data segment starts too soon after it: ~3.5 KiB once,
   4196 bytes on 2026-12-12 ("Cannot allocate 4196 bytes for SCE data at end of segment 0"),
   when one page past a page boundary left between 4096 and 8191 bytes and the code ended
   just short of a boundary. Two pages past it now: at least 8 KiB, at most 12 KiB. */
SECTIONS
{
  . = ALIGN(0x1000) + 0x2000;
}
INSERT AFTER .eh_frame;
