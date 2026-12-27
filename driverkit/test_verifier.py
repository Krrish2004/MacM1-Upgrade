"""Run after build-policy.zsh. Verify rejection of invalid target metadata."""
from pathlib import Path
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory

here = Path(__file__).resolve().parent
source = (here.parent / 'local-captures/driverkit-policy/policy.o').read_bytes()
def update(offset, value):
    b = bytearray(source)
    struct.pack_into('<I', b, offset, value)
    return b

offset = 32
for _ in range(struct.unpack_from('<I', source, 16)[0]):
    cmd, size = struct.unpack_from('<II', source, offset)
    if cmd == 0x32:
        break
    offset += size
else:
    raise SystemExit('Missing build command in test object')

cases = [b'', source[:31], source[:60], update(0, 0), update(4, 0x01000007),
         update(12, 2), update(36, 0), update(offset, 0),
         update(offset+8, 1), update(offset+20, 1000)]
with TemporaryDirectory() as tmp:
    path = Path(tmp) / 'sample.o'
    for index, data in enumerate([source] + cases):
        path.write_bytes(data)
        proc = subprocess.run([sys.executable, here / 'verify_object.py', path],
                              capture_output=True)
        if (proc.returncode == 0) != (index == 0) or b'Traceback' in proc.stderr:
            raise SystemExit(f'Unexpected result in case {index}: {proc.stderr!r}')
print(f'Accepted the DriverKit object and rejected {len(cases)} invalid inputs')
