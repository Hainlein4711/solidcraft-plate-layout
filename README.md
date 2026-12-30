# Print Plate Layout for SolidCraft

![Print Plate Layout overview](images/workshop-card.png)

Pack multi-part SolidCraft assemblies onto one or more 3D-printer build plates in one click. **Print Plate Layout** supports Bambu Lab (`X1 / P1 / A1`, `H2S`, `H2D Single/Dual`, `A1 mini`), Prusa (`MK4 / CORE One`, `XL`), Voron (`300 / 350`), Ender 3, or any **Custom** bed dimensions, drops parts onto `Z = 0`, adds reference build-plate slabs, and optionally generates a printable A4 or US Letter `Plate Layout` Drawing sheet.

**Requires SolidCraft 0.70.0 or newer.**

## Install

1. **SolidCraft Workshop:** Open Print Plate Layout on [SolidCraft Workshop](https://workshop.solidcraft.io) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-plate-layout
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

| Tool | In the Plate Layout drop-down | Description |
|---|---|---|
| `plate-layout.arrange-plates` | **Arrange on Print Plates** | Packs all printable bodies onto 1..N build plates along `+X`, optionally rotates 90° in Z, drops to `Z = 0`, adds reference plate slabs, and optionally creates a printable A4 or US Letter `Plate Layout` sheet (millimetres or inches). |
| `plate-layout.add-plate-frame` | **Add Reference Build Plate** | Creates a 1.5 mm visual build-plate reference slab below `Z = 0` for any printer preset or custom bed size. |
| `plate-layout.check-fit` | **Check Build Volume Fit** | Read-only check reporting whether all parts fit on a single plate, how many plates are needed, bed utilization, and any parts exceeding X/Y/Z limits. |
| `plate-layout.plate-panel` | **Live Plate Layout Panel** | Opens the docked **Plate Layout** live panel with plate assignments, part dimensions (mm/in), fit status, and quick toolbar actions. |

## Supported Printer Presets

- **Bambu Lab X1 / P1 / A1:** `256 × 256 × 256 mm`
- **Bambu Lab H2S:** `340 × 320 × 340 mm`
- **Bambu Lab H2D (Single-Nozzle):** `325 × 320 × 325 mm`
- **Bambu Lab H2D (Dual-Nozzle):** `300 × 320 × 325 mm`
- **Bambu Lab A1 mini:** `180 × 180 × 180 mm`
- **Prusa MK4 / CORE One:** `250 × 210 × 220 mm`
- **Prusa XL:** `360 × 360 × 360 mm`
- **Voron 2.4 / Trident 300:** `300 × 300 × 280 mm`
- **Voron 2.4 / Trident 350:** `350 × 350 × 330 mm`
- **Ender 3 / 220 mm:** `220 × 220 × 250 mm`
- **Custom:** enter any `50–1000 mm` X/Y/Z dimensions directly in the dialog.

## Previews

| Single-plate pack (Bambu 256 mm) | Multi-plate pack (A1 mini 180 mm) | Reference build plate |
|---|---|---|
| ![Single-plate pack](images/arrange-bambu.png) | ![Multi-plate pack](images/arrange-multi-plate.png) | ![Reference build plate](images/plate-frame.png) |

## Works well with

- **[Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export)** — Export all arranged bodies as per-part STLs/OBJs plus `BOM.csv` and `PRINT-NOTES.md`.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Run printability preflight, heat-set insert bosses, and tolerance tests before slicing.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Generate multi-part enclosures and pack base, lid, and brackets onto your build plate.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [Battery Holders](https://workshop.solidcraft.io/plugin/hainlein/battery-holders), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://workshop.solidcraft.io/plugin/hainlein/fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Latches & Joints](https://workshop.solidcraft.io/plugin/hainlein/latches-joints), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Propellers & Impellers](https://workshop.solidcraft.io/plugin/hainlein/propellers), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Build & Test

```bash
./build.sh
```

## Feedback

Found a bug or missing a printer preset? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/plate-layout) or [open an issue](https://github.com/Hainlein4711/solidcraft-plate-layout/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Print Plate Layout is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).

### Live Docked Panel

![Live Plate Layout Panel in SolidCraft](images/live-panel.png)
