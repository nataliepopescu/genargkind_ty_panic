#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_public;

use rustc_public::ty::GenericArgKind;

fn main() {
    for impl_def in rustc_public::all_trait_impls() {
        for genarg in &impl_def.trait_impl().value.args().0 {
            match genarg {
                GenericArgKind::Type(ty) => {
                    println!("ty.kind(): {:?}", ty.kind());
                }
                _ => {}
            }
        }
    }
}

