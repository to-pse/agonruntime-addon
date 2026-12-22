// Copyright (c) 2026 Tobias Erichsen
// SPDX-License-Identifier: MIT
fn check_indcall(m: &mut Ram, sym: &BTreeMap<&str, u32>) {
    fn until(cpu: &mut Cpu, m: &mut Ram, pc: u32) {
        for _ in 0..128 {
            if cpu.state.pc() == pc {
                return;
            }
            cpu.execute_instruction(m);
        }
        panic!("expected PC {pc:x}, got {:x}", cpu.state.pc());
    }

    let (iy, hl) = (sym["_iy_target"], sym["_hl_target"]);
    assert_ne!(iy, hl);
    // The third argument also puts a valid alternative target in HL
    // at the compiler-generated CALL. Use nontrivial upper bytes throughout.
    let (a, b, c) = (0x654321, 0x123456, hl);
    let (call, sp) = (0xc0000, 0xaffc0);
    for (entry, helper, target, result) in [
        ("__indcall", "__indcall", iy, a - b + c),
        ("__indcallhl", "__indcallhl", hl, a + b - c),
        ("_call_iy", "__indcall", iy, a - b + c),
    ] {
        let compiled = entry != helper;
        let mut cpu = Cpu::new();
        cpu.state.reg.adl = true;
        cpu.state.reg.madl = true;
        cpu.state.set_pc(call);
        m.poke(call, 0xcd); // CALL entry
        m._poke24(call + 1, sym[entry]);
        let mut arg = sp;
        if compiled {
            m._poke24(arg, iy);
            arg += 3;
        }
        for value in [a, b, c] {
            m._poke24(arg, value);
            arg += 3;
        }
        for (reg, value) in [(AF, 0x5aa5), (BC, 0xabc123), (DE, 0x987654),
                             (IX, 0x345678), (IY, iy), (HL, hl), (SP, sp)] {
            cpu.state.reg.set24(reg, value);
        }
        until(&mut cpu, m, sym[helper]);
        let regs = &cpu.state.reg;
        assert_eq!((regs.get24(IY), regs.get24(HL)), (iy, hl));
        let saved = [AF, BC, DE, HL, IX, IY, SP].map(|r| (r, regs.get24(r)));
        let frame = regs.get24(SP);
        let resume = m._peek24(frame);
        assert_eq!(m.peek(resume - 4), 0xcd);
        assert_eq!(m._peek24(resume - 3), sym[helper]);
        until(&mut cpu, m, target);
        for (reg, value) in saved {
            assert_eq!(cpu.state.reg.get24(reg), value, "{entry}: {reg:?}");
        }
        for (offset, value) in [(0, resume), (3, a), (6, b), (9, c)] {
            assert_eq!(m._peek24(frame + offset), value);
        }
        until(&mut cpu, m, resume);
        assert_eq!(cpu.state.reg.get24(SP), frame + 3);
        assert_eq!(cpu.state.reg.get24(HL), result);
        until(&mut cpu, m, call + 4);
        assert_eq!(cpu.state.reg.get24(SP), sp);
        assert_eq!(cpu.state.reg.get24(IX), 0x345678);
        assert_eq!(cpu.state.reg.get24(HL), result + u32::from(compiled));
    }
}
