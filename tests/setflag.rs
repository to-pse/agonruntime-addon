// SPDX-License-Identifier: MIT
// Execute CALL __setflag from scratch RAM; compare the state across CALL/RET.
fn check_setflag(m: &mut Ram, addr: u32) {
    let call = 0xc0000;
    m.poke(call, 0xcd);
    m._poke24(call + 1, addr);
    let saved = [(BC, 0xabcdef), (DE, 0x123456), (HL, 0x789abc),
                 (IX, 0x345678), (IY, 0x56789a), (SP, 0xb0000)];
    let mut c = Cpu::new();
    c.state.reg.adl = true;
    c.state.reg.madl = true;
    // Cover every F byte, then actual signed comparisons in both directions.
    for i in 0..260 {
        for (reg, value) in saved {
            c.state.reg.set24(reg, value);
        }
        c.state.set_pc(call);
        if i < 256 {
            c.state.reg.set24(AF, 0xa500 | i);
        } else {
            let (a, b) = [(7, 2), (2, 7), (0x80, 1), (0x7f, 0xff)][(i - 256) as usize];
            c.state.reg.set8(Reg8::A, a);
            m.poke(call - 2, 0xfe); // CP n
            m.poke(call - 1, b);
            c.state.set_pc(call - 2);
            c.execute_instruction(m);
            assert_eq!(c.state.reg.get24(AF) & 4 != 0, i >= 258);
        }
        let af = c.state.reg.get24(AF);
        for _ in 0..16 {
            c.execute_instruction(m);
            if c.state.pc() == call + 4 {
                break;
            }
        }
        assert_eq!(c.state.pc(), call + 4);
        assert_eq!(c.state.reg.get24(AF), af ^ ((af & 4) << 5));
        if i >= 256 {
            assert_eq!(c.state.reg.get24(AF) & 128 != 0, matches!(i, 257 | 258));
        }
        for (reg, value) in saved {
            assert_eq!(c.state.reg.get24(reg), value, "{reg:?} case {i}");
        }
    }
}
