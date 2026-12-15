"""Runs theattyr in a terminal of its own and presses keys on a schedule,
so the headless preview recording shows the theatre being used.

    python3 -I drive.py SCHEDULE -- COMMAND...

SCHEDULE is "seconds:key,seconds:key,...", keys as Python escapes
("\\x1b[B" is Down, "\\r" is Enter). The last key should quit.
"""
import fcntl, os, pty, select, struct, sys, termios, time

def main():
    sep = sys.argv.index("--")
    schedule = []
    for item in sys.argv[1].split(","):
        at, key = item.split(":", 1)
        schedule.append((float(at), key.encode().decode("unicode_escape").encode()))
    cmd = sys.argv[sep + 1:]
    size = fcntl.ioctl(sys.stdout.fileno(), termios.TIOCGWINSZ, b"\0" * 8)
    pid, fd = pty.fork()
    if pid == 0:
        os.execvp(cmd[0], cmd)
    fcntl.ioctl(fd, termios.TIOCSWINSZ, size)
    start = time.monotonic()
    while True:
        now = time.monotonic() - start
        while schedule and schedule[0][0] <= now:
            os.write(fd, schedule.pop(0)[1])
        ready, _, _ = select.select([fd], [], [], 0.02)
        if ready:
            try:
                data = os.read(fd, 65536)
            except OSError:
                break
            if not data:
                break
            os.write(sys.stdout.fileno(), data)
    os.waitpid(pid, 0)

main()
