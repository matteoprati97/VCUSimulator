# VCUSimulator

Applicativo desktop Windows (Rust + egui) per simulare il messaggio CAN `Vehicle` del DBC `GIAMARO_SW_DBC_R02`.

## Funzioni

- Slider RPM con min/max configurabili
- Sweep RPM automatico min->max->min (start/stop, step e tick configurabili)
- Controllo marcia con frecce su/giu (0..9)
  - `0 = N`
  - `1..8 = marce avanti`
  - `9 = R`
- Invio CAN periodico via PCAN (manuale o automatico)
- Selezione canale PCAN USB (`USB1..USB16`)
- Selezione bitrate (default `50 kbit/s`)

## Messaggio CAN inviato

- `ID`: `0x700`
- `Tipo`: Extended (29-bit)
- `DLC`: 8
- `Layout` (DBC):
  - Byte 0-1: `RPM` (uint16, little endian)
  - Byte 2-3: `RPMLimiter` (uint16, little endian, impostato al max RPM corrente)
  - Byte 4: `VehicleLight` (uint8)
  - Byte 5-6: `BatteryVoltage` (uint16, little endian)
  - Byte 7 (bits 0..3): `Gear`

## Prerequisiti

1. Windows
2. Driver PEAK installati
3. `PCANBasic.dll` disponibile nel sistema (tipicamente con installazione PEAK)
4. Rust toolchain installata

## Esecuzione

```powershell
cd VCUSimulator
cargo run
```

Se in alcuni ambienti Windows compare un errore di archiviazione Rust su path con spazi (es. OS error 87), usa un target dir corto:

```powershell
$env:CARGO_TARGET_DIR="C:\Temp\VCUSimTarget"
cargo run
```

## Build Release

```powershell
cd VCUSimulator
cargo build --release
```

Eseguibile output:

`target\release\VCUSimulator.exe`
