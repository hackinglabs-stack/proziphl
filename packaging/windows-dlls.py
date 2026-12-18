"""Bundle only runtime DLLs imported by the application and its DLLs."""
from pathlib import Path
import re
import shutil
import subprocess
import sys

objdump, directory, stage, install, remove = sys.argv[1:]
directory = Path(directory)
stage = Path(stage)
available = {path.name.lower(): path for path in directory.iterdir() if path.suffix.lower() == ".dll"}
pending = [stage / "ProZipHL.exe"]
bundled = {}
system = set("""
    advapi32 bcrypt bcryptprimitives cfgmgr32 combase comctl32 comdlg32 crypt32
    d3d11 d3d12 d3dcompiler_47 dbghelp dcomp dwmapi dwrite dxgi dxguid gdi32
    imm32 iphlpapi kernel32 kernelbase mpr msvcrt ncrypt ntdll ole32 oleacc
    oleaut32 opengl32 powrprof propsys psapi rpcrt4 secur32 setupapi shell32
    shlwapi ucrtbase user32 userenv usp10 uxtheme version winhttp winmm winspool
    wintrust ws2_32 wtsapi32 xmllite
""".split())

while pending:
    binary = pending.pop()
    imports = subprocess.check_output([objdump, "-p", str(binary)], text=True)
    for dependency in re.findall(r"DLL Name:\s*(\S+)", imports):
        key = dependency.lower()
        if key in bundled:
            continue
        # Windows DLLs are never bundled, even when the MinGW directory has a
        # replacement (MSYS2 Mesa ships a software opengl32.dll, for example).
        if key.removesuffix(".dll") in system or key.startswith(("api-ms-win-", "ext-ms-win-")):
            continue
        dll = available.get(key)
        if dll is None:
            raise SystemExit(f"{binary.name}: missing {dependency} in {directory}")
        bundled[key] = dll.name
        destination = stage / dll.name
        shutil.copyfile(dll, destination)
        pending.append(destination)

if not any(name.startswith("libarchive-") for name in bundled):
    raise SystemExit("The Windows build does not import the expected libarchive DLL.")

with Path(install).open("w", encoding="utf-8") as add, Path(remove).open("w", encoding="utf-8") as delete:
    for name in sorted(bundled.values()):
        print(f'  File "${{PAYLOAD}}\\{name}"', file=add)
        print(f'  Delete "$INSTDIR\\{name}"', file=delete)
    licenses = stage / "Licenze"
    for path in sorted(licenses.rglob("*"), reverse=True):
        relative = "\\".join(path.relative_to(stage).parts)
        command = "RMDir" if path.is_dir() else "Delete"
        print(f'  {command} "$INSTDIR\\{relative}"', file=delete)
    print('  RMDir "$INSTDIR\\Licenze"', file=delete)
