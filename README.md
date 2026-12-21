# FreeFox

## Hogyan indultunk?
2HB FoxComm verziója kilett publikálva, emiatt program alapján, megtudtuk kérni, a tesztőleges AI modelleket, hogy recreálják Rust-ba a programot (Nem, nem AI választotta én mondtam neki). Amit még megkellet oldanunk, az Assetek megszerzése, erre nem térek ki külön mivel szeretném Ernőt idegesíteni ha megtalálja. Miután ezt össze dobtuk közel 1$-ba került api creditek használatával, azóta is visszasírom azt az 1 dollárom. 

## Mi hiányzik?
- Amit nem oldottam meg, az a PowerPoint Animációk és a féléves töltések. Majdnem minden ugyan úgy müködik, és átvannak konvertálva, hogy standalon modon müködjön (fogalmam sincs, nem teszteltem mivel linuxot használok) 

## Támogatás
- Számlaszám 10 ft telefonszám stb, amúgy nem viccelek, nem kell támogatni, ha esetleg van olyan dolog amit észrevettetek, hogy nincs megoldva abba tudtok segíteni, hogy vagy egy issue-t csináltok, vagy egy pull requestbe javítjátok. 

## Ami kell hozzá

- Rust (1.85 vagy újabb, mert edition 2024): https://rustup.rs
- Windows target:
  ```sh
  rustup target add x86_64-pc-windows-gnu
  ```
- Linuxon még:
  - MinGW-w64 a linkeléshez (pl. Arch: `mingw-w64-gcc`, Debian/Ubuntu: `gcc-mingw-w64-x86-64`)
  - Wine, ha futtatni is akarod (`cargo run` / `cargo test`)

A `.cargo/config.toml` alapból a `x86_64-pc-windows-gnu` targetre buildel, és Linuxon wine-nal futtat.

## Build

```sh
cargo build --release
```

Az exe itt lesz: `target/x86_64-pc-windows-gnu/release/freefox.exe`

## Futtatás

```sh
cargo run --release
```

## Tesztek

```sh
cargo test
```

## Funfact
Bent hagytam az asseteket amiket kiszedtem, csináljatok vele amit akartok.
