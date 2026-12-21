; OS syscalls and memory (ADR 0065). Include after include/kernal.asm.
; JSR an entry: carry clear on success; carry set with ERRNO in A on
; failure. Paths are NUL-terminated strings at PATHPTR, resolved from the
; current directory inside the mounted root. Data moves through IOBUF.
; Emits no bytes.

SYSOPEN  = $DA00 ; open PATHPTR with OMODE -> FD, SIZE, DFLAG
SYSREAD  = $DA03 ; read up to 256 bytes from FD into IOBUF -> COUNT (0 at end)
SYSWRITE = $DA06 ; write COUNT bytes from IOBUF to FD
SYSCLOSE = $DA09 ; close FD ($FF closes every handle)
SYSRDIR  = $DA0C ; next entry of directory FD: name in IOBUF, COUNT = name length (0 at end), DFLAG, SIZE
SYSCHDIR = $DA0F ; change the current directory to PATHPTR
SYSMKDIR = $DA12 ; make the directory PATHPTR
SYSGETCWD = $DA15 ; current directory into CWDBUF, NUL-terminated
SYSEXEC  = $DA18 ; load the /bin program or path at PATHPTR -> ENTRY; error text in IOBUF
SYSSCREEN = $DA1B ; A nonzero: terminal full screen; A zero: line input
SHELL    = $DA1E ; shell cold entry
SHABORT  = $DA21 ; host-stopped program: print IOBUF, then prompt
SHWARM   = $DA24 ; prompt again (the monitor's X returns here)
SYSLOAD  = $DA27 ; load the file at PATHPTR (a path, never /bin) -> ENTRY; error text in IOBUF
SYSREMOVE = $DA2A ; remove the file PATHPTR (EISDIR for a directory)
SYSRENAME = $DA2D ; move PATHPTR to the NUL-terminated path in IOBUF (into it when a directory)
SYSSTAT  = $DA30 ; describe PATHPTR: SIZE, DFLAG, and its modification time in seconds as 4 bytes at IOBUF
SYSQUEUE = $DA33 ; queue the NUL-terminated line at PATHPTR for the shell to run when the program returns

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

FILECMD  = $D0C0 ; file device (ADR 0099): store a command here to run it
FILEERR  = $D0C1 ; result: 0 or an error code
FILEHND  = $D0C2 ; handle in and out
FILEMOD  = $D0C3 ; open mode
FILEPTH  = $D0C4 ; path pointer (2 bytes)
FILEBUF  = $D0C6 ; buffer pointer (2 bytes)
FILECNT  = $D0C8 ; byte count (2 bytes, at most 256)
FILEDIR  = $D0CA ; result: $80 for a directory
FILESIZ  = $D0CB ; result: size (3 bytes)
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
EEXIST   = 17 ; file exists
ENOTDIR  = 20 ; not a directory
EISDIR   = 21 ; is a directory
EMFILE   = 24 ; no free handle
EBUILD   = 200 ; SYSEXEC: a .asm or .c file; its path is in IOBUF (the shell queues run)
EFBIG    = 27 ; file too large
ENOSYS   = 38 ; no mounted root
