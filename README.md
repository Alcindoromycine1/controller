# Controller!

<img width="1092" height="1089" alt="3D Model Render" src="./cad/render.png" />

This is my very first custom hardware module for the hackxpansion console! It combines a physical rotary encoder knob with two extra push buttons so you can easily scroll through menus, tweak settings, and jump straight into games with tactile controls.

## Design
Since this was my first time jumping into hardware design, I wanted to build something super practical for menu navigation without taking up too much space. 

I decided to combine a standard EC11 rotary encoder (with its built-in center push switch) alongside two standalone micro-tactile push buttons. The encoder handles physical spinning controls for scrolling lists or adjusting levels, while the buttons give you direct action controls for selecting items or going back.

## Schematic
I created this schematic using KiCad. Since I'm still getting the hang of circuit design, I kept the routing straightforward by connecting the encoder pins (GPIO0 & GPIO1), the two external buttons (GPIO2 & GPIO3), and the encoder shaft button (GPIO4) directly to the hackxpansion pin headers.

<img width="1422" height="764" alt="KiCad Schematic" src="./pcb/schematic_preview.png" />

It's a pretty clean and simple layout, but it gets the job done for my first board design!

## Layout
<img width="965" height="1197" alt="PCB Layout" src="./pcb/layout_preview.png" />

The board layout was sized specifically to slide right into a single hackxpansion module slot. It uses a standard 2-layer PCB with solid ground planes on both top and bottom to keep signals stable and clean. 

You can inspect the design directly in your browser using the [Live Interactive PCB Layout (KiCanvas)](https://kicanvas.org/?file=https%3A%2F%2Fraw.githubusercontent.com%2FAlcindoromycine1%2Fcontroller%2Frefs%2Fheads%2Fmain%2Fpcb%2Fcontroller.kicad_pcb&repo=https%3A%2F%2Fgithub.com%2FAlcindoromycine1%2Fcontroller%2Ftree%2Fmain%2Fpcb).

## Case & 3D Model
I modeled the enclosure in Fusion 360 using the hackxpansion base template for reference. The shell holds the PCB securely using two M2 screws from the back, keeping everything tight so the knob and buttons don't wobble when pressed.

<img width="1576" height="1047" alt="CAD Assembly Front View" src="./cad/cad_front_preview.png" />
<img width="1314" height="1042" alt="CAD Assembly Internal View" src="./cad/cad_internal_preview.png" />

Check out the interactive 3D model via the [Fusion 360 Live Web Link](https://a360.co/4zAqAot).

## Software & Hardware Config
The driver for this module was built using Rust and the `xpanse-api` framework! 

* **Public Project Page:** [https://hackxpansion.hackclub.com/explore/1k:36k](https://hackxpansion.hackclub.com/explore/1k:36k)
* **MD0 Resistor:** 1kΩ (R1K)
* **MD1 Resistor:** 36kΩ (R36K)

The driver maps the input pins as follows:
* `GPIO0` & `GPIO1` -> Rotary Encoder rotation
* `GPIO2` -> Button A
* `GPIO3` -> Button B
* `GPIO4` -> Encoder Shaft Push Switch (Button X)

The firmware setup code lives inside the [`/firmware`](./firmware) folder in this repository. 

# BOM

| Component / Vendor | Quantity | Unit Price ($) | Link |
|--------------------|----------|----------------|------|
| ALPSALPINE EC11 Encoder | 1 | 2.24 | [LCSC C202365](https://www.lcsc.com/product-detail/Rotary-Encoders_ALPSALPINE-EC11E18244AU_C202365.html) |
| SHOU HAN 6x6 Tactile Switches | 2 | 0.05 | [LCSC C393938](https://www.lcsc.com/product-detail/C393938.html) |
| 0805 1kΩ Resistor (MD0) | 1 | 0.01 | [LCSC C2889523](https://www.lcsc.com/product-detail/chip-resistor-surface-mount_vo-0805-5-1k_C2889523.html) |
| 0805 36kΩ Resistor (MD1) | 1 | 0.01 | [LCSC](https://www.lcsc.com) |
| PCB Fabrication (JLCPCB) | 1 | 4.00 | [JLCPCB](https://jlcpcb.com) |
| Printing Legion 3D Printed Case | 1 | 10.00 | Custom Print |
| Shipping Costs | 1 | 17.00 | N/A |
| **Total Cost** | | | **$33.37** |
