// Copyright (c) 2026 Tobias Erichsen
// SPDX-License-Identifier: MIT
use ez80::Reg16::*;
use ez80::*;

struct Ram(Vec<u8>, Vec<(u16, u8)>);
impl Machine for Ram {
    fn peek(&self, a: u32) -> u8 {
        self.0[a as usize]
    }
    fn poke(&mut self, a: u32, v: u8) {
        self.0[a as usize] = v
    }
    fn port_in(&mut self, port: u16) -> u8 {
        match port {
            0xa3 => 0x06, // PD_DDR: preserve the low nibble
            0x9e => 0xa5, // PC_DR
            0xa2 => 0x5a, // PD_DR
            _ => panic!("unexpected port read: {port:x}"),
        }
    }
    fn port_out(&mut self, port: u16, value: u8) {
        self.1.push((port, value));
    }
    fn use_cycles(&self, _: i32) {}
}
