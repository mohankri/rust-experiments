# Rust Experiments
A sandbox repository to run Rust Experiments. Create a `codespace` using this repository.

## License

```shell
All rights reserved. For more information contact support@pyjamacafe.com
```

# Build and Cross Compile BareMetal Rust

```shell
rustup target add thumbv7em-none-eabi

rustc --target thumbv7em-none-eabi --crate-type bin -C link-arg=-Tlink.ld main.rs

rustc --target thumbv7em-none-eabi -O -C linker=arm-none-eabi-gcc -C link-arg=-Tlink.ld -C link-arg=-nostartfiles main.rs -o main.elf

```

# Verify output
```

$ arm-none-eabi-objdump -d main.elf

main.elf:     file format elf32-littlearm


Disassembly of section .text:

08000010 <Reset>:
 8000010:       b580            push    {r7, lr}
 8000012:       466f            mov     r7, sp
 8000014:       e7fe            b.n     8000014 <Reset+0x4>

```

# Execute

```shell
# Run the main.elf and wait...
qemu-system-arm -machine stm32vldiscovery -nographic -kernel main.elf -S -s

# Run multiarch gdb
gdb-multiarch main.elf

No debugging symbols found in main.elf)
>>> target remote :1234
>>> b Reset
>>> continue

>>> exit # exit from gdb
```