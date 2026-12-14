//! Count successful paths through the import-free shape probe only.
//! Adds the pinned static weights, function entry and bulk memory lengths.
//! This is an estimate. It does not simulate IC block prepayment or page fees.
use std::convert::Infallible;
use wasm_encoder::{
    CodeSection, ConstExpr, ExportKind, ExportSection, Function, GlobalSection, GlobalType,
    Instruction::*,
    Module, ValType,
    reencode::{Error, Reencode, utils},
};
use wasmparser::{Operator, Parser};

#[derive(Clone, Copy)]
pub enum WasmMemoryType {
    Wasm32,
    Wasm64,
}

// Local, digest-checked extract of the reviewed instruction_to_cost source.
include!(env!("KECCAK_COST_RS"));

struct Meter {
    memory: WasmMemoryType,
    counter: u32,
}

impl Meter {
    fn charge(&self, func: &mut Function, weight: u64) {
        if weight > 0 {
            func.instruction(&GlobalGet(self.counter))
                .instruction(&I64Const(weight as i64))
                .instruction(&I64Add)
                .instruction(&GlobalSet(self.counter));
        }
    }

    // Save and restore the byte count on top of the original operand stack.
    fn charge_length(&self, func: &mut Function, wide: bool) {
        let temp = self.counter + 1 + u32::from(wide);
        func.instruction(&GlobalSet(temp))
            .instruction(&GlobalGet(self.counter))
            .instruction(&GlobalGet(temp));
        if !wide {
            func.instruction(&I64ExtendI32U);
        }
        func.instruction(&I64Add)
            .instruction(&GlobalSet(self.counter))
            .instruction(&GlobalGet(temp));
    }
}

type Result = std::result::Result<(), Error<Infallible>>;

impl Reencode for Meter {
    type Error = Infallible;

    fn parse_global_section(
        &mut self,
        globals: &mut GlobalSection,
        section: wasmparser::GlobalSectionReader<'_>,
    ) -> Result {
        utils::parse_global_section(self, globals, section)?;
        self.counter = globals.len();
        let global = |val_type| GlobalType {
            val_type,
            mutable: true,
            shared: false,
        };
        globals.global(global(ValType::I64), &ConstExpr::i64_const(0));
        globals.global(global(ValType::I32), &ConstExpr::i32_const(0));
        globals.global(global(ValType::I64), &ConstExpr::i64_const(0));
        Ok(())
    }

    fn parse_export_section(
        &mut self,
        exports: &mut ExportSection,
        section: wasmparser::ExportSectionReader<'_>,
    ) -> Result {
        utils::parse_export_section(self, exports, section)?;
        exports.export("cost", ExportKind::Global, self.counter);
        Ok(())
    }

    fn parse_memory_section(
        &mut self,
        memories: &mut wasm_encoder::MemorySection,
        section: wasmparser::MemorySectionReader<'_>,
    ) -> Result {
        assert_eq!(section.count(), 1);
        let memory = section.into_iter().next().unwrap()?;
        self.memory = if memory.memory64 {
            WasmMemoryType::Wasm64
        } else {
            WasmMemoryType::Wasm32
        };
        memories.memory(self.memory_type(memory)?);
        Ok(())
    }

    fn parse_function_body(
        &mut self,
        code: &mut CodeSection,
        body: wasmparser::FunctionBody<'_>,
    ) -> Result {
        let mut func = self.new_function_with_parsed_locals(&body)?;
        self.charge(&mut func, 1);
        for op in body.get_operators_reader()? {
            let op = op?;
            self.charge(&mut func, instruction_to_cost(&op, self.memory));
            match op {
                Operator::MemoryFill { .. } | Operator::MemoryCopy { .. } => {
                    self.charge_length(&mut func, matches!(self.memory, WasmMemoryType::Wasm64))
                }
                Operator::MemoryInit { .. } | Operator::TableInit { .. } => {
                    self.charge_length(&mut func, false)
                }
                Operator::TableFill { .. } | Operator::TableCopy { .. } => {
                    panic!("unexpected bulk table operation")
                }
                _ => {}
            }
            func.instruction(&self.instruction(op)?);
        }
        code.function(&func);
        Ok(())
    }
}

fn main() {
    for path in std::env::args().skip(1) {
        let mut module = Module::new();
        let mut meter = Meter {
            memory: WasmMemoryType::Wasm32,
            counter: 0,
        };
        meter
            .parse_core_module(&mut module, Parser::new(0), &std::fs::read(&path).unwrap())
            .unwrap();
        std::fs::write(path + ".meter", module.finish()).unwrap();
    }
}
