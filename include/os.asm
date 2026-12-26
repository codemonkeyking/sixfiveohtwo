; OS syscalls and memory (ADR 0065). Include after include/kernal.asm.
; JSR an entry: carry clear on success; carry set with ERRNO in A on
; failure. Paths are NUL-terminated strings at PATHPTR, resolved from the
; current directory inside the mounted root. Data moves through IOBUF.
; Emits no bytes.

SYSOPEN  = $D900 ; open PATHPTR with OMODE -> FD, SIZE, DFLAG
SYSREAD  = $D903 ; read up to 256 bytes from FD into IOBUF -> COUNT (0 at end)
SYSWRITE = $D906 ; write COUNT bytes from IOBUF to FD
SYSCLOSE = $D909 ; close FD ($FF closes every handle)
SYSRDIR  = $D90C ; next entry of directory FD: name in IOBUF, COUNT = name length (0 at end), DFLAG, SIZE
SYSCHDIR = $D90F ; change the current directory to PATHPTR
SYSMKDIR = $D912 ; make the directory PATHPTR
SYSGETCWD = $D915 ; current directory into CWDBUF, NUL-terminated
SYSEXEC  = $D918 ; load the /bin program or path at PATHPTR -> ENTRY; error text in IOBUF
SYSSCREEN = $D91B ; A nonzero: terminal full screen; A zero: line input
SHELL    = $D91E ; shell cold entry
SHABORT  = $D921 ; host-stopped program: print IOBUF, then prompt
SHWARM   = $D924 ; prompt again (the monitor's X returns here)
SYSLOAD  = $D927 ; load the file at PATHPTR (a path, never /bin) -> ENTRY; error text in IOBUF
SYSREMOVE = $D92A ; remove the file PATHPTR (EISDIR for a directory)
SYSRENAME = $D92D ; move PATHPTR to the NUL-terminated path in IOBUF (into it when a directory)
SYSSTAT  = $D930 ; describe PATHPTR: SIZE, DFLAG, and its modification time in seconds as 4 bytes at IOBUF
SYSCLEAR = $D936 ; restore the boot palette, blank the text page, and make the next prompt white on black
SYSQUEUE = $D933 ; queue the NUL-terminated line at PATHPTR for the shell to run when the program returns (16 lines of up to 79 characters in aux bank 1; EFBIG when full or too long)

SYSSLOT  = $FCD8 ; point the memory manager at IOBUF and slot A (0-254) of the 64-byte slots in bank 1 from $7800; then store 0 (stash) or 1 (fetch) to $0887
SYSCOLS  = $FC20 ; print the NUL-terminated names of slots 0 on in columns: $50 = how many (1-255), $51 = the longest (1-38 characters) (ADR 0127)

SHGETLN  = $BB0C ; read a typed line with the shell's line editor: SHLINEN characters at SHLINE; carry set for Ctrl+D on an empty line; uses $B0-$B5 (ADR 0151)
SHLINE   = $0200
SHLINEN  = $B0

SYSERRT  = $D870 ; A = an error code: returns the address of its text in A (low) and X (high) (ADR 0128)
SYSNUM8  = $EF33 ; print the 24-bit number at $42-$44 as eight right-aligned columns; uses $42-$49 (ADR 0128)
SYSMATCH = $EA1C ; carry set when the name in IOBUF matches the pattern (* and ?) from $0200 + X to $0200 + ($B4); X is not 0; uses $B8, $B9 (ADR 0128)

PATHPTR  = $A0 ; path pointer lo (hi at $A1)
PATHPTRH = $A1
FD       = $A2 ; file handle 0-3
OMODE    = $A3 ; open mode: 0 read, 1 write (create/truncate), 2 append
COUNT    = $A4 ; byte count lo (0-256)
COUNTH   = $A5
ERRNO    = $A6 ; 0 or an error code below
DFLAG    = $A7 ; $80 when the entry is a directory
SIZE     = $A8 ; file size, 3 bytes little-endian ($A8-$AA)
ENTRY    = $AB ; EXEC entry address lo (hi at $AC)
ENTRYH   = $AC
EXITST   = $AD ; exit status: nonzero stops the shell's queued lines
ARGPTR   = $AE ; argument text after the command word, NUL-terminated (hi at $AF)
ARGPTRH  = $AF

FILECMD  = $08C0 ; file device (ADR 0099): store a command here to run it
FILEERR  = $08C1 ; result: 0 or an error code
FILEHND  = $08C2 ; handle in and out
FILEMOD  = $08C3 ; open mode
FILEPTH  = $08C4 ; path pointer (2 bytes)
FILEBUF  = $08C6 ; buffer pointer (2 bytes)
FILECNT  = $08C8 ; byte count (2 bytes, at most 256)
FILEDIR  = $08CA ; result: $80 for a directory
FILESIZ  = $08CB ; result: size (3 bytes)
FOPEN    = 1 ; commands
FREAD    = 2
FWRITE   = 3
FCLOSE   = 4
FCLOSEAL = 5
FREADDIR = 6
FCHDIR   = 7
FMKDIR   = 8
FGETCWD  = 9
FREMOVE  = 10
FRENAME  = 11
FSTAT    = 12
FSEEK    = 13 ; the next read starts at FILESIZ

IOBUF    = $0400 ; 256-byte I/O buffer
CWDBUF   = $0500 ; current directory text from SYSGETCWD
OMREAD   = 0
OMWRITE  = 1
OMAPPEND = 2

ERRIO    = 5  ; I/O error
ENOENT   = 2  ; no such file or directory
ENOEXEC  = 8  ; not an executable (or it writes firmware)
EBADF    = 9  ; bad file handle
EACCES   = 13 ; outside the mounted root
EBUSY    = 16 ; the file is the output of the command that reads it
EEXIST   = 17 ; file exists
ENOTDIR  = 20 ; not a directory
EISDIR   = 21 ; is a directory
EINVAL   = 22 ; bad argument, or not a file KWAVPLAY can play
EMFILE   = 24 ; no free handle
EBUILD   = 200 ; SYSEXEC: a .asm or .c file; its path is in IOBUF (the shell queues run)
EFBIG    = 27 ; file too large
ENOSYS   = 38 ; no mounted root
; Codes of the shell's own messages, for SYSERRT only.
EMFA     = 128 ; missing file after
EMCN     = 129 ; missing command near |
EMC      = 130 ; missing command
EMTMR    = 131 ; too many redirects
EMMIS    = 132 ; misplaced redirect
EMTWO    = 133 ; too many commands
EMLNG    = 134 ; redirect paths too long
EMARGS   = 135 ; too many arguments
EMWILD   = 136 ; misplaced wildcard
EMCNF    = 137 ; command not found, with a new line
EMMISS   = 138 ; missing operand
EMMANY   = 139 ; too many operands
