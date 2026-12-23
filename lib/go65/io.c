/* io.c: POSIX-style file I/O over the go65 OS syscalls (ADR 0071).
 *
 * cc65's stdio (fopen, fread, fprintf, ...) calls open, read, write, and
 * close. fds 0-2 are the console: output goes through PRINTN and input
 * through RDKEY, so the shell's < and > redirection applies. fds 3-6 are
 * the OS handles 0-3. Reads go to the file device itself (ADR 0099), which puts
 * just the bytes asked for in the caller's buffer, so no handle needs a buffer
 * of its own. */

#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <unistd.h>

unsigned char __fastcall__ go65_sys(unsigned entry);
void __fastcall__ go65_cout(char c);
char go65_rdkey(void);
void __fastcall__ k_printn(const void* buf, unsigned len);
void go65_closeall_link(void);

#define SYSOPEN   0xD900u
#define SYSREAD   0xD903u
#define SYSWRITE  0xD906u
#define SYSCLOSE  0xD909u
#define SYSREMOVE 0xD92Au
#define SYSRENAME 0xD92Du
#define SYSSTAT   0xD930u
#define SYSQUEUE  0xD933u

#define PATHPTR (*(const char**)0xA0)
#define FD      (*(unsigned char*)0xA2)
#define OMODE   (*(unsigned char*)0xA3)
#define COUNT   (*(unsigned*)0xA4)
#define IOBUF   ((char*)0x0400)
#define STDSTAT (*(volatile unsigned char*)0x08A0)

/* The file device: 256 bytes at most for each command. */
#define FILECMD (*(volatile unsigned char*)0x08C0)
#define FILEERR (*(volatile unsigned char*)0x08C1)
#define FILEHND (*(volatile unsigned char*)0x08C2)
#define FILEBUF (*(char* volatile*)0x08C6)
#define FILECNT (*(volatile unsigned*)0x08C8)
#define FREAD   2

#define STDIN_REDIRECTED 0x40
#define STDHOLD 0x01

#define CONSOLE  3
#define HANDLES  4
#define LINEMAX  128

#define OS_ENOENT  2
#define OS_EIO     5
#define OS_ENOEXEC 8
#define OS_EBADF   9
#define OS_EACCES  13
#define OS_EBUSY   16
#define OS_EEXIST  17
#define OS_EINVAL  22
#define OS_EMFILE  24
#define OS_ENOSYS  38

static unsigned char isopen[HANDLES];

static char line[LINEMAX + 1];
static unsigned char llen;
static unsigned char lpos;

/* Map an OS (Linux-style) error code to a cc65 errno constant. */
int __fastcall__ _osmaperrno(unsigned char oserror)
{
    switch (oserror) {
    case OS_ENOENT:  return ENOENT;
    case OS_EIO:     return EIO;
    case OS_ENOEXEC: return ENOEXEC;
    case OS_EBADF:   return EBADF;
    case OS_EACCES:  return EACCES;
    case OS_EBUSY:   return EBUSY;
    case OS_EEXIST:  return EEXIST;
    case OS_EINVAL:  return EINVAL;
    case OS_EMFILE:  return EMFILE;
    case OS_ENOSYS:  return ENOSYS;
    }
    return EUNKNOWN;
}

static int handle(int fd)
{
    int h = fd - CONSOLE;
    if (h < 0 || h >= HANDLES || !isopen[h]) {
        return -1;
    }
    return h;
}

int open(const char* name, int flags, ...)
{
    unsigned char e;
    if (flags & O_APPEND) {
        OMODE = 2;
    } else if (flags & (O_WRONLY | O_CREAT | O_TRUNC)) {
        OMODE = 1;
    } else {
        OMODE = 0;
    }
    go65_closeall_link();
    PATHPTR = name;
    e = go65_sys(SYSOPEN);
    if (e != 0) {
        return _mappederrno(e);
    }
    isopen[FD] = 1;
    return FD + CONSOLE;
}

int __fastcall__ close(int fd)
{
    int h;
    if (fd >= 0 && fd < CONSOLE) {
        return 0;
    }
    h = handle(fd);
    if (h < 0) {
        return _mappederrno(OS_EBADF);
    }
    isopen[h] = 0;
    FD = h;
    return _mappederrno(go65_sys(SYSCLOSE));
}

/* go65_closeall closes every OS handle; closeall.s runs it at exit. */
void go65_closeall(void)
{
    FD = 0xFF;
    go65_sys(SYSCLOSE);
    memset(isopen, 0, sizeof isopen);
}

/* Read one console line into line[]: echo, Backspace, Ctrl+D on an empty
 * line for end of input. Redirected input is read without echo. */
static void readline(void)
{
    char c;
    unsigned char redirected = STDSTAT & STDIN_REDIRECTED;
    llen = 0;
    lpos = 0;
    if (!redirected) {
        STDSTAT = STDHOLD;
    }
    for (;;) {
        c = go65_rdkey();
        if (c == 0x0D) {
            line[llen++] = '\n';
            if (!redirected) {
                go65_cout('\n');
            }
            break;
        }
        if (c == 0x04) {
            if (llen == 0 || redirected) {
                break;
            }
            continue;
        }
        if (c == 0x08 || c == 0x7F) {
            if (llen > 0 && !redirected) {
                --llen;
                go65_cout(0x08);
                go65_cout(' ');
                go65_cout(0x08);
            }
            continue;
        }
        if ((unsigned char)c < 0x20 && c != '\t') {
            continue;
        }
        if (llen < LINEMAX - 1) {
            line[llen++] = c;
            if (!redirected) {
                go65_cout(c);
            }
        }
    }
    if (!redirected) {
        STDSTAT = 0;
    }
}

int __fastcall__ read(int fd, void* buf, unsigned count)
{
    char* out = (char*)buf;
    unsigned done = 0;
    unsigned n;
    int h;
    unsigned char e;

    if (fd >= 0 && fd < CONSOLE) {
        if (lpos == llen) {
            readline();
        }
        while (done < count && lpos < llen) {
            out[done++] = line[lpos++];
        }
        return done;
    }
    h = handle(fd);
    if (h < 0) {
        return _mappederrno(OS_EBADF);
    }
    while (done < count) {
        n = count - done;
        FILEHND = h;
        FILEBUF = out + done;
        FILECNT = n > 256 ? 256 : n;
        FILECMD = FREAD;
        e = FILEERR;
        if (e != 0) {
            return _mappederrno(e);
        }
        n = FILECNT;
        if (n == 0) {
            break;
        }
        done += n;
    }
    _oserror = 0;
    return done;
}

int __fastcall__ write(int fd, const void* buf, unsigned count)
{
    const char* in = (const char*)buf;
    unsigned done = 0;
    unsigned n;
    int h;
    unsigned char e;

    if (fd >= 0 && fd < CONSOLE) {
        k_printn(buf, count);
        return count;
    }
    h = handle(fd);
    if (h < 0) {
        return _mappederrno(OS_EBADF);
    }
    while (done < count) {
        n = count - done;
        if (n > 256) {
            n = 256;
        }
        memcpy(IOBUF, in + done, n);
        FD = h;
        COUNT = n;
        e = go65_sys(SYSWRITE);
        if (e != 0) {
            return _mappederrno(e);
        }
        done += n;
    }
    _oserror = 0;
    return count;
}

/* remove() in cc65's library calls _sysremove and maps the result. */
unsigned char __fastcall__ _sysremove(const char* name)
{
    PATHPTR = name;
    return go65_sys(SYSREMOVE);
}

/* rename() in cc65's library calls _sysrename and maps the result. The
 * destination travels in IOBUF (ADR 0085). */
unsigned char __fastcall__ _sysrename(const char* oldname, const char* newname)
{
    if (strlen(newname) > 255) {
        return OS_ENOENT;
    }
    strcpy(IOBUF, newname);
    PATHPTR = oldname;
    return go65_sys(SYSRENAME);
}

/* go65_stat: SYSSTAT leaves the time at IOBUF (ADR 0095). */
int go65_stat(const char* path, unsigned char* buf)
{
    PATHPTR = path;
    if (go65_sys(SYSSTAT) != 0) {
        return -1;
    }
    memcpy(buf, IOBUF, 4);
    return 0;
}

/* go65_queue: the shell runs the line when this program returns. */
int go65_queue(const char* line)
{
    PATHPTR = line;
    return go65_sys(SYSQUEUE) == 0 ? 0 : -1;
}
