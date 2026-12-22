// Copyright (c) 2026 Tobias Erichsen
// SPDX-License-Identifier: MIT
// Execute the linked wrapper and a C caller. Model only MOS function 1Eh.
fn check_kbmap(m: &mut Ram, sym: &BTreeMap<&str, u32>) {
    let (call, sp, ix, iy) = (0xc0000, 0xaffc0, 0x345678, 0xabcdef);
    let entry = sym["_mos_getkbmap"];
    // Include a map spanning a 64 KiB boundary and the top of ADL memory.
    for map in [0x0bc405, 0x12fff8, 0xfffff0] {
        for i in 0..16 {
            m.poke(map + i, 0xa5 ^ (i as u8 * 13));
        }
        for target in [entry, sym["_checked_map"]] {
            let mut c = Cpu::new();
            c.state.reg.adl = true;
            c.state.reg.madl = true;
            c.state.set_pc(call);
            m.poke(call, 0xcd);
            m._poke24(call + 1, target);
            m._poke24(sp, 0x123456);
            for (reg, value) in [(IX, ix), (IY, iy), (SP, sp), (HL, 0x765432),
                                 (BC, 0x987654), (DE, 0x13579b)] {
                c.state.reg.set24(reg, value);
            }
            let (mut services, mut low) = (0, sp);
            for _ in 0..4096 {
                let pc = c.state.pc();
                if pc == call + 4 {
                    break;
                }
                let r = &mut c.state.reg;
                low = low.min(r.get24(SP));
                if m.peek(pc) == 0x5b && m.peek(pc + 1) == 0xcf {
                    assert_eq!(r.get8(Reg8::A), 0x1e);
                    if services < 2 {
                        assert_eq!(pc, entry + 4);
                        if target == entry {
                            assert_eq!(r.get24(SP), sp - 6);
                            assert_eq!(m._peek24(sp - 6), ix);
                        }
                    } else {
                        // The independent SDK row accessor must visit rows 0..15.
                        assert_eq!(r.get24(DE), services - 2);
                    }
                    services += 1;
                    r.set24(IX, map);
                    c.state.set_pc(pc + 2);
                } else {
                    c.execute_instruction(m);
                }
            }
            assert_eq!(c.state.pc(), call + 4);
            let r = &c.state.reg;
            assert_eq!(r.get24(HL), map);
            assert_eq!(r.get24(SP), sp);
            assert_eq!(m._peek24(sp), 0x123456);
            assert_eq!(r.get24(IX), ix);
            if target == entry {
                assert_eq!(services, 1);
                assert_eq!(low, sp - 9);
                assert_eq!(r.get24(IY), iy);
                assert_eq!(r.get24(BC), 0x987654);
                assert_eq!(r.get24(DE), 0x13579b);
            } else {
                assert_eq!(services, 18);
            }
        }
    }
    println!("ADL PASS: keyboard map, 3 pointers, direct and C calls, 16 rows");
}
