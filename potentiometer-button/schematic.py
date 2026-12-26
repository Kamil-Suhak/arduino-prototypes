# /// script
# requires-python = ">=3.11"
# dependencies = ["schemdraw>=0.23"]
# ///

from pathlib import Path
import schemdraw
import schemdraw.elements as elm

def generate_diagram():
    out = Path(__file__).with_name("schematic.svg")
    with schemdraw.Drawing(file=str(out), show=False) as d:
        d.config(fontsize=11, font='monospace', bgcolor='white')

        # Arduino Uno represented as a clean IC block with only the pins we use
        uno = (
            elm.Ic()
            .side('R', spacing=1.6, pad=1.0)
            .pin(name='5V', side='R', pin='5V')
            .pin(name='A0', side='R', pin='A0')
            .pin(name='D2', side='R', pin='D2')
            .pin(name='GND', side='R', pin='GND')
            .label('Arduino Uno', loc='center', fontsize=12)
        )
        d += uno

        # --- 1. Potentiometer Voltage Divider (5V -> Pot -> GND, wiper -> A0) ---
        d += elm.Line().right(1.5).at(uno.pin5V)
        d += elm.Dot()
        d.push()

        # Top rail label
        d += elm.Vdd().label('+5V')
        d.pop()

        # Vertical potentiometer down toward GND
        pot = elm.Potentiometer().down(3.5).label('B10K\nPot', loc='bottom', ofst=0.4)
        d += pot

        # Wiper tap back to A0
        d += elm.Line().left().tox(uno.absanchors['A0']).at(pot.tap)
        d += elm.Line().to(uno.absanchors['A0'])

        # --- 2. Pushbutton Branch (D2 -> Button -> GND) ---
        d += elm.Line().right(4.2).at(uno.absanchors['D2'])
        btn = elm.Button().down(1.8).label('Pushbutton\n(Active-Low)', loc='bottom', ofst=0.4)
        d += btn

        # --- 3. Shared Ground Bus (mirrors your 5-hole GND bus on the mini breadboard) ---
        gnd_y = min(pot.end.y, btn.end.y) - 0.8

        # Drop pot bottom leg to GND bus
        d += elm.Line().down().toy(gnd_y).at(pot.end)
        pot_gnd = d.here
        d += elm.Dot()

        # Drop button bottom leg to GND bus
        d += elm.Line().down().toy(gnd_y).at(btn.end)
        btn_gnd = d.here

        # Tie button GND -> pot GND -> Uno GND pin
        d += elm.Line().to(pot_gnd)
        d += elm.Line().left().tox(uno.absanchors['GND'])
        d += elm.Line().to(uno.absanchors['GND'])

        # Ground symbol on the shared bus
        d += elm.Ground().at(pot_gnd)


if __name__ == "__main__":
    generate_diagram()

