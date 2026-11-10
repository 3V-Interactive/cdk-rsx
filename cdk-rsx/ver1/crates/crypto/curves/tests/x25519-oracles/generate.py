"""Freeze synthetic X25519 answers using the system OpenSSL C EVP backend."""
import ctypes as C
import ssl  # Loads the pinned system OpenSSL C library, without using TLS.
import hashlib
import json
from pathlib import Path

library = next(Path(x.split()[-1]) for x in Path('/proc/self/maps').read_text().splitlines() if '/libcrypto.so' in x)
lib = C.CDLL(str(library))
U8 = C.c_ubyte
Buf = U8 * 32
for name in ['EVP_PKEY_new_raw_private_key_ex', 'EVP_PKEY_new_raw_public_key_ex']:
    fn = getattr(lib, name)
    fn.argtypes = [C.c_void_p, C.c_char_p, C.c_char_p, C.POINTER(U8), C.c_size_t]
    fn.restype = C.c_void_p
lib.EVP_PKEY_CTX_new.argtypes = [C.c_void_p, C.c_void_p]
lib.EVP_PKEY_CTX_new.restype = C.c_void_p
lib.EVP_PKEY_derive_init.argtypes = [C.c_void_p]
lib.EVP_PKEY_derive_set_peer.argtypes = [C.c_void_p, C.c_void_p]
lib.EVP_PKEY_derive.argtypes = [C.c_void_p, C.POINTER(U8), C.POINTER(C.c_size_t)]
lib.EVP_PKEY_CTX_free.argtypes = [C.c_void_p]
lib.EVP_PKEY_free.argtypes = [C.c_void_p]
lib.OpenSSL_version.argtypes = [C.c_int]
lib.OpenSSL_version.restype = C.c_char_p

def derive(private, public):
    key = lib.EVP_PKEY_new_raw_private_key_ex(None, b'X25519', None, Buf.from_buffer_copy(private), 32)
    peer = lib.EVP_PKEY_new_raw_public_key_ex(None, b'X25519', None, Buf.from_buffer_copy(public), 32)
    assert key and peer
    ctx = lib.EVP_PKEY_CTX_new(key, None)
    assert ctx
    try:
        assert lib.EVP_PKEY_derive_init(ctx) == 1
        assert lib.EVP_PKEY_derive_set_peer(ctx, peer) == 1
        out, length = Buf(), C.c_size_t(32)
        valid = lib.EVP_PKEY_derive(ctx, out, C.byref(length)) == 1
        assert not valid or length.value == 32
        return bytes(out) if valid else bytes(32), valid
    finally:
        lib.EVP_PKEY_CTX_free(ctx)
        lib.EVP_PKEY_free(key)
        lib.EVP_PKEY_free(peer)

def seed(domain, index):
    return hashlib.sha256(b'IC X25519 explicit-output C oracle\0' + domain + index.to_bytes(8, 'little')).digest()

rows = []
for i in range(100):
    rows.append((f'independent-{i}', seed(b'private', i), seed(b'peer', i)))
p = 2**255 - 19
for i in range(19):
    for high in range(2):
        rows.append((f'noncanonical-{i}-high{high}', seed(b'alias', i), (p+i+(high<<255)).to_bytes(32, 'little')))
for i in range(256):
    rows.append((f'u-bit-{i}', seed(b'bit', i), (1<<i).to_bytes(32, 'little')))
for private in [bytes(32), bytes([255])*32]:
    for u in [0, 1, p-1, p, p+1, 2**255-1, 2**256-1]:
        rows.append((f'boundary-{private[0]}-{u}', private, u.to_bytes(32, 'little')))
data = bytearray()
verdicts = []
for label, private, public in rows:
    result, valid = derive(private, public)
    data += private + public + result + bytes([valid])
    verdicts.append({'label':label, 'valid':valid})
base = Path(__file__).resolve().parent
(base/'openssl-x25519.dat').write_bytes(data)
library = next(Path(x.split()[-1]) for x in Path('/proc/self/maps').read_text().splitlines() if '/libcrypto.so' in x)
receipt = {'oracle':lib.OpenSSL_version(0).decode(), 'library':str(library), 'library_sha256':hashlib.sha256(library.read_bytes()).hexdigest(), 'fixture_sha256':hashlib.sha256(data).hexdigest(), 'records':len(rows), 'record_bytes':97, 'schema':'private32 || peer-u32 || expected32 || valid-u8; synthetic native test fixture only', 'valid':sum(x['valid'] for x in verdicts), 'rows':verdicts, 'primary_api_docs':['https://docs.openssl.org/3.6/man3/EVP_PKEY_new/', 'https://docs.openssl.org/3.6/man7/EVP_PKEY-X25519/'], 'license':'No OpenSSL implementation is copied; oracle outputs from synthetic inputs are frozen for native tests.'}
(base/'SOURCE.json').write_text(json.dumps(receipt, indent=2)+'\n')
print(receipt['oracle'], receipt['records'], receipt['valid'], receipt['fixture_sha256'])
