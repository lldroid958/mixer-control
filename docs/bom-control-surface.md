# Control surface BOM estimate (one 8-channel bank)

ASSUMPTION: the whole estimate rests on the layout in `docs/decisions.md` open item 9 (8 faders, 32 touch encoders, one touch screen per bank).
Bank size, encoder count and surface-to-controller transport are still open.
Prices are rough USD budgetary figures (±30%), not quotes. No numbers here come from the spec repo.
The controller SoM, nodes, FPGA boards and Mac are out of scope.

| # | Item | Qty | Prototype (qty 1) | Volume (~100 banks) | Basis |
|---|---|---|---|---|---|
| 1 | Motorized 100 mm touch-sensitive faders | 8 | 240 | 145 | ~\$30 / ~\$18 each (ALPS-class) |
| 2 | Fader motor drivers (H-bridge) | 8 | 16 | 10 | |
| 3 | Touch encoders: encoder + cap-touch + small display | 32 | 320 | 200 | ~\$10 / ~\$6 each, 1.3" class OLED/IPS |
| 4 | Select / solo / mute buttons with LEDs | 24 | 36 | 20 | |
| 5 | Bank, mode, bus-select, page, copy/paste buttons | ~15 | 25 | 15 | count is a guess |
| 6 | Meters (LED ladders) or per-fader displays | 8 | 48 | 30 | |
| 7 | Touch screen, ~15" wide, capacitive, with driver board | 1 | 200 | 120 | size set by 8 channel columns |
| 8 | Surface compute (CM5 + carrier, or i.MX8M Plus SoM) | 1 | 130 | 90 | only if the surface runs its own UI client |
| 9 | I/O MCUs (STM32), expanders, mux, LED drivers | - | 70 | 45 | |
| 10 | Display drivers / SPI muxing for 32 encoder displays | - | 30 | 20 | |
| 11 | Power: 24 V motor supply, regulators | - | 50 | 30 | |
| 12 | Ethernet PHY, magjack, connectors, cabling | - | 60 | 30 | |
| 13 | PCBs (fader board, encoder board, interconnect) | - | 300 | 60 | prototype is a short run |
| 14 | Enclosure, panels, fader caps, knob caps, printing | - | 500 | 150 | prototype is machined or fabricated |
| | **Total** | | **≈ \$2,000** | **≈ \$950** | |

Excluded: assembly labour, NRE and tooling, certification (EMC/CE/FCC), shipping, and spares.
Volume figures also leave out margin.

## What moves the number

- **Surface compute (row 8, ~\$100):** drops out if the surface is a web UI client on a separate device, or if the controller SoM drives the screen directly.
- **Touch screen (row 7):** the largest single part after the enclosure. A smaller or split screen saves ~\$50–100.
- **Encoder displays (row 3):** the biggest line at volume. Fewer than 32 encoders, or segment displays instead of graphic ones, cuts it substantially.
- **Faders (row 1):** non-touch or non-motorized faders cut ~\$10 each, but sends-on-faders needs motorized.
- **Multiple banks:** rows 1–7 and 9–10 scale per bank. Rows 8, 11 and 12 and one enclosure share are roughly fixed, so a 3-bank surface is ~2.6× one bank.
- **Preamp hardware:** it is specified in the spec repo (THAT6263 or THAT1580/PGA2500, `G6K-2F-Y` pad/phantom relays, `74HC595` latches, vocal transformers, 4x TLV320ADC5140 for 16 inputs), but it sits on the node/analog board, not on the surface. It is out of scope here and the surface BOM does not change. The surface only needs the controls (gain, pad, +48V), which fit on the existing encoders and buttons. GAP-06 (preamp part choice) is still open and could change the gain range shown on the encoders.
