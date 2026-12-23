"""Independent, pinned v1 unsigned 32-bit LE record oracle for 10,003 ID/value pairs."""
from hashlib import sha256
from struct import pack
EXPECTED_SUM=297261257
EXPECTED_SHA='281d8274ca8edd959eb8070cf03159bc03d16b9349af8d485975d277d7f2178d'
def check(records):
    if len(records)!=10003 or any(i!=n for n,(i,v) in enumerate(records)):raise AssertionError('ordered IDs')
    raw=b''.join(pack('<II',i,v) for i,v in records)
    if sum(v for _,v in records)!=EXPECTED_SUM:raise AssertionError('fixture sum')
    if sha256(raw).hexdigest()!=EXPECTED_SHA:raise AssertionError('fixture digest')
rows=[(i,(17*i+3)%65521) for i in range(10003)]
check(rows)
for broken in (rows[:-1],[(0,4)]+rows[1:],[(0,20),(1,3)]+rows[2:]):
    try:check(broken)
    except AssertionError:continue
    raise AssertionError('mutation passed')
print('10,003 ordered pairs, sum and SHA-256 matched. Three corruptions rejected, including a sum-preserving swap.')
print(EXPECTED_SUM,EXPECTED_SHA)
