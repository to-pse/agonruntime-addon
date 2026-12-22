// Copyright (c) 2026 Tobias Erichsen
// SPDX-License-Identifier: MIT
// Execute the three linked wrappers. Only the RST.LIL 08h service is modeled.
fn check_fatfs(m: &mut Ram, sym: &BTreeMap<&str, u32>) {
    let (call, sp) = (0xc0000, 0xaffc0);
    let (file, buffer, actual) = (0x76540, 0x84560, 0x9abcd);
    let (ix, iy) = (0x345678, 0xabcdef);
    let cases = [
        // MOS function, requested bytes, status, transferred bytes
        (0x80, 0, 0, 0),
        (0x80, 0, 8, 0), // FR_EXIST
        (0x80, 0, 10, 0), // FR_WRITE_PROTECTED
        (0x83, 0, 0, 0),
        (0x83, 0x10003, 0, 0x10003),
        (0x83, 0xffffff, 0, 0xffffff),
        (0x83, 0xffffff, 0, 0xabc123), // short, FR_OK
        (0x83, 0x123456, 1, 0x10203), // short, FR_DISK_ERR
        (0x83, 0x10000, 9, 0), // FR_INVALID_OBJECT
        (0x81, 0, 0, 0),
        (0x81, 0, 1, 0),
        (0x81, 0, 9, 0),
    ];
    for (api, length, status, count) in cases {
        let (entry, stack) = match api {
            0x80 => ("_ffs_fopen", 3),
            0x81 => ("_ffs_fclose", 0),
            _ => ("_rt_ffs_write", 6),
        };
        let mut c = Cpu::new();
        c.state.reg.adl = true;
        c.state.reg.madl = true;
        c.state.set_pc(call);
        m.poke(call, 0xcd);
        m._poke24(call + 1, sym[entry]);
        m._poke24(sp, file);
        m._poke24(sp + 3, buffer);
        m._poke24(sp + 6, if api == 0x80 { 0x55aa06 } else { length });
        m._poke24(sp + 9, actual);
        m._poke24(actual, 0xdeadbe);
        m.poke(actual - 1, 0xa5);
        m.poke(actual + 3, 0x5a);
        for (reg, value) in [(IX, ix), (IY, iy), (SP, sp), (HL, 0x123456)] {
            c.state.reg.set24(reg, value);
        }
        let mut seen = false;
        for _ in 0..32 {
            let pc = c.state.pc();
            if pc == call + 4 {
                break;
            }
            if m.peek(pc) == 0x5b && m.peek(pc + 1) == 0xcf {
                assert!(!seen);
                seen = true;
                let r = &mut c.state.reg;
                assert_eq!(r.get8(Reg8::A), api);
                assert_eq!(r.get24(SP), sp - 3 - stack);
                assert_eq!(r.get24(HL), file);
                if api != 0x81 {
                    assert_eq!(r.get24(DE), buffer);
                }
                if api == 0x80 {
                    assert_eq!(r.get8(Reg8::C), 6);
                }
                if api == 0x83 {
                    assert_eq!(r.get24(BC), length);
                    r.set24(BC, count);
                }
                // The wrappers must not derive the result from HL or DE.
                r.set24(HL, 0x121314);
                r.set24(DE, 0x876543);
                r.set8(Reg8::A, status);
                c.state.set_pc(pc + 2);
            } else {
                c.execute_instruction(m);
            }
        }
        assert!(seen);
        assert_eq!(c.state.pc(), call + 4);
        let r = &c.state.reg;
        assert_eq!(r.get24(SP), sp);
        assert_eq!(r.get24(IX), ix);
        assert_eq!(r.get24(IY), iy);
        assert_eq!(r.get8(Reg8::A), status);
        assert_eq!(m._peek24(actual), if api == 0x83 { count } else { 0xdeadbe });
        assert_eq!((m.peek(actual - 1), m.peek(actual + 3)), (0xa5, 0x5a));
    }
    println!("ADL PASS: {} direct FatFS ABI cases", cases.len());
}
