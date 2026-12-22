// Copyright (c) 2026 Tobias Erichsen
// SPDX-License-Identifier: MIT
fn check_bdivu(m: &mut Ram, sym: &BTreeMap<&str, u32>) {
    let (call, sp) = (0xc0000, 0xaffc0);
    let helper = sym["__bdivu"];
    m.poke(call, 0xcd);
    for entry in [helper, sym["_divide"]] {
        m._poke24(call + 1, entry);
        for n in 0..=255u32 {
            // Only raw SDK assembly has an observable zero-divisor case.
            for d in u32::from(entry != helper)..=255 {
                let expected = n.checked_div(d).unwrap_or(0xff);
                let mut c = Cpu::new();
                c.state.reg.adl = true;
                c.state.reg.madl = true;
                c.state.set_pc(call);
                let bc = if entry == helper { 0xab0000 | n << 8 | d } else { 0x56789a };
                for (reg, value) in [(AF, 0x5aa5), (BC, bc), (DE, 0x987654), (HL, 0x765432),
                                     (IX, 0x345678), (IY, 0xabcdef), (SP, sp)] {
                    c.state.reg.set24(reg, value);
                }
                // Poison the high bytes of the compiler's three-byte argument slots.
                m._poke24(sp, 0x123400 | n);
                m._poke24(sp + 3, 0xfedc00 | d);
                let mut steps = 0;
                let mut until = |c: &mut Cpu, m: &mut Ram, pc| {
                    while c.state.pc() != pc {
                        steps += 1;
                        assert!(steps < 128, "stalled at {:x}: {n}/{d}", c.state.pc());
                        c.execute_instruction(m);
                    }
                };
                until(&mut c, m, helper);
                let r = &c.state.reg;
                assert_eq!(r.get24(BC) & 0xffff, n << 8 | d);
                let saved = [BC, DE, HL, IX, IY].map(|reg| (reg, r.get24(reg)));
                let frame = r.get24(SP);
                let resume = m._peek24(frame);
                assert_eq!(m.peek(resume - 4), 0xcd);
                assert_eq!(m._peek24(resume - 3), helper);
                m.poke(frame - 10, 0xa5);
                until(&mut c, m, sym["__bdvrmu"]);
                assert_eq!(c.state.reg.get24(SP), frame - 9);
                until(&mut c, m, resume);
                for (reg, value) in saved {
                    assert_eq!(c.state.reg.get24(reg), value, "{reg:?} at {n}/{d}");
                }
                assert_eq!(c.state.reg.get24(SP), frame + 3);
                assert_eq!(m.peek(frame - 10), 0xa5);
                assert_eq!(u32::from(c.state.reg.get8(Reg8::A)), expected, "{n}/{d}");
                until(&mut c, m, call + 4);
                assert_eq!(u32::from(c.state.reg.get8(Reg8::A)), expected);
                assert_eq!(c.state.reg.get24(SP), sp);
                assert_eq!(c.state.reg.get24(IX), 0x345678);
                assert_eq!(m._peek24(sp), 0x123400 | n);
                assert_eq!(m._peek24(sp + 3), 0xfedc00 | d);
            }
        }
    }
    println!("ADL PASS: __bdivu, 65280 pairs direct and via C, 256 raw zero divisors");
}
