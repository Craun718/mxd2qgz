"""从经过校验的 Microsoft 映射表生成 StdFont 的小端查表数据。"""

from hashlib import sha256
from pathlib import Path
from struct import pack
import sys

TABLES = (
    (936, 0x8140, 0xFEFF, 21791,
     "b86f601c575e9ab457380b6f7abef03c75499cc6075bdc8b4b27f3f2de74bf6a"),
    (1252, 0x80, 0x9F, 27,
     "f607ae328b4dff5e9bfef725f5fff0ae23f38797f8a5b95998a0d2735c0e8fad"),
)


def generate(source_dir, output_dir):
    for page, start, end, entries, expected_digest in TABLES:
        source = source_dir / f"CP{page}.TXT"
        raw = source.read_bytes()
        if sha256(raw).hexdigest() != expected_digest:
            raise ValueError(f"{source} 的 SHA-256 与已核对版本不一致")

        table = [0] * (end - start + 1)
        for line in raw.decode("ascii").splitlines():
            fields = line.partition("#")[0].split()
            if len(fields) != 2:
                continue
            key, value = (int(field, 16) for field in fields)
            if start <= key <= end:
                if table[key - start] != 0 or not 0 < value <= 0xFFFF:
                    raise ValueError(f"{source} 含重复项或超出 u16 的映射")
                table[key - start] = value

        if sum(value != 0 for value in table) != entries:
            raise ValueError(f"{source} 的映射条目数异常")
        (output_dir / f"cp{page}.bin").write_bytes(pack(f"<{len(table)}H", *table))


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("用法: python3 generate.py <CP*.TXT 所在目录> <输出目录>")
    generate(Path(sys.argv[1]), Path(sys.argv[2]))
