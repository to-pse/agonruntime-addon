// Copyright (c) 2026 Tobias Erichsen
// SPDX-License-Identifier: MIT
// Execute the linked wrappers. Only the RST.LIL 08h service is modeled.
fn check_fatfs(m: &mut Ram, sym: &BTreeMap<&str, u32>) {
    let (call, sp) = (0xc0000, 0xaffc0);
    let (file, buffer, actual) = (0x76540, 0x84560, 0x9abcd);
    let (ix, iy) = (0x345678, 0xabcdef);
    // Requested bytes, status in A, transferred bytes in BC.
    let transfers = [
        (0, 0, 0),
        (0x10003, 0, 0x10003),
        (0xffffff, 0, 0xffffff),
        (0xffffff, 0, 0xabc123), // short, FR_OK
        (0x123456, 1, 0x10203), // short, FR_DISK_ERR
        (0x10000, 9, 0), // FR_INVALID_OBJECT
    ];
    // Entry, MOS service, saved bytes at RST, cases.
    let cases = [
        ("_ffs_fopen", 0x80, 3, &[(0, 0, 0), (0, 8, 0), (0, 10, 0)][..]),
        ("_ffs_fclose", 0x81, 0, &[(0, 0, 0), (0, 1, 0), (0, 9, 0)]),
        ("_ffs_fread", 0x82, 3, &transfers),
        ("_ffs_fwrite", 0x83, 3, &transfers),
        ("_rt_ffs_write", 0x83, 6, &transfers),
        ("_ffs_feof", 0x8e, 0, &[(0, 0, 0), (0, 1, 0)]),
        ("_ffs_ferror", 0x90, 0, &[(0, 0, 0), (0, 1, 0), (0, 2, 0)]),
    ];
    let calls = cases.iter().flat_map(|&(entry, api, stack, rows)| {
        rows.iter().map(move |&row| (entry, api, stack, row))
    });
    let mut passed = 0;
    for (entry, api, stack, (length, status, count)) in calls {
        let sdk_transfer = matches!(entry, "_ffs_fread" | "_ffs_fwrite");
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
        let mut low = sp;
        for _ in 0..32 {
            let pc = c.state.pc();
            low = low.min(c.state.reg.get24(SP));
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
                if matches!(api, 0x80 | 0x82 | 0x83) {
                    assert_eq!(r.get24(DE), buffer);
                }
                if api == 0x80 {
                    assert_eq!(r.get8(Reg8::C), 6);
                }
                if api == 0x82 || api == 0x83 {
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
        assert_eq!(low, sp - 3 - if sdk_transfer { 6 } else { stack });
        assert_eq!(r.get24(IX), ix);
        assert_eq!(r.get24(IY), iy);
        assert_eq!(r.get8(Reg8::A), status);
        if sdk_transfer {
            assert_eq!(r.get24(HL), count);
        }
        assert_eq!(m._peek24(actual), if entry == "_rt_ffs_write" { count } else { 0xdeadbe });
        assert_eq!((m.peek(actual - 1), m.peek(actual + 3)), (0xa5, 0x5a));
        passed += 1;
    }
    println!("ADL PASS: {passed} direct FatFS ABI cases");
}
