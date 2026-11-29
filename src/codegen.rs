use std::collections::HashMap;
use std::str::FromStr;

use cranelift_codegen::ir::{
    AbiParam, Block as MachineBlock, InstBuilder, MemFlags, StackSlotData, StackSlotKind,
    Type as MachineType, Value,
    condcodes::{FloatCC, IntCC},
    types::{F64, I8, I64},
};
use cranelift_codegen::settings::Configurable;
use cranelift_codegen::{Context, isa, settings};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{DataDescription, DataId, FuncId, Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use target_lexicon::Triple;

use crate::hir::{
    Block, Expr, Expression, FileOperation, FunctionBody, LengthKind, ListOperation, Program,
    Statement,
};
use crate::layout::{RecordLayout, Storage};
use crate::syntax::{Operator, Type};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Windows,
    Linux,
}

impl Target {
    pub fn host() -> Result<Self, String> {
        match (std::env::consts::ARCH, std::env::consts::OS) {
            ("x86_64", "windows") => Ok(Self::Windows),
            ("x86_64", "linux") => Ok(Self::Linux),
            _ => Err("the host target is unsupported; choose --target explicitly".into()),
        }
    }

    pub fn executable(self) -> &'static str {
        match self {
            Self::Windows => "exe",
            Self::Linux => "out",
        }
    }

    fn triple(self) -> &'static str {
        match self {
            Self::Windows => "x86_64-pc-windows-gnu",
            Self::Linux => "x86_64-unknown-linux-gnu",
        }
    }
}

type BackendResult<T> = Result<T, Box<dyn std::error::Error>>;

fn value_type(ty: Type, pointer: MachineType) -> MachineType {
    match Storage::of(ty) {
        Some(Storage::Integer64) => I64,
        Some(Storage::Float64) => F64,
        Some(Storage::Byte) => I8,
        Some(Storage::Pointer) => pointer,
        None => unreachable!("void has no value representation"),
    }
}

#[derive(Clone, Copy)]
enum Runtime {
    PrintInteger,
    PrintBoolean,
    PrintText,
    TextEquals,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Neg,
    BufferNew,
    BufferPush,
    BufferPop,
    BufferEmpty,
    BufferDrop,
    FileRead,
    FileWrite,
    PrintFileStatus,
    FloatPrint,
    TextRetain,
    TextDrop,
    TextConcat,
    TextLength,
    TextBytes,
    BufferLength,
    ListNew,
    ListPush,
    ListPop,
    ListGet,
    ListSet,
    ListLength,
    ListDrop,
    Assert,
    FloatToInteger,
}

impl Runtime {
    const ALL: [Self; 34] = [
        Self::PrintInteger,
        Self::PrintBoolean,
        Self::PrintText,
        Self::TextEquals,
        Self::Add,
        Self::Sub,
        Self::Mul,
        Self::Div,
        Self::Rem,
        Self::Neg,
        Self::BufferNew,
        Self::BufferPush,
        Self::BufferPop,
        Self::BufferEmpty,
        Self::BufferDrop,
        Self::FileRead,
        Self::FileWrite,
        Self::PrintFileStatus,
        Self::FloatPrint,
        Self::TextRetain,
        Self::TextDrop,
        Self::TextConcat,
        Self::TextLength,
        Self::TextBytes,
        Self::BufferLength,
        Self::ListNew,
        Self::ListPush,
        Self::ListPop,
        Self::ListGet,
        Self::ListSet,
        Self::ListLength,
        Self::ListDrop,
        Self::Assert,
        Self::FloatToInteger,
    ];

    fn declaration(self) -> (&'static str, &'static [Type], Type) {
        use Type::{Buffer, Float64, IntList, Integer, Text, Void};

        // The C runtime exchanges Boolean values as int64_t.
        match self {
            Self::PrintInteger => ("niron_print_integer", &[Integer], Void),
            Self::PrintBoolean => ("niron_print_boolean", &[Integer], Void),
            Self::PrintText => ("niron_print_text", &[Text], Void),
            Self::TextEquals => ("niron_text_equals", &[Text, Text], Integer),
            Self::Add => ("niron_add", &[Integer, Integer], Integer),
            Self::Sub => ("niron_sub", &[Integer, Integer], Integer),
            Self::Mul => ("niron_mul", &[Integer, Integer], Integer),
            Self::Div => ("niron_div", &[Integer, Integer], Integer),
            Self::Rem => ("niron_rem", &[Integer, Integer], Integer),
            Self::Neg => ("niron_neg", &[Integer], Integer),
            Self::BufferNew => ("niron_buffer_new", &[], Buffer),
            Self::BufferPush => ("niron_buffer_push", &[Buffer, Integer], Void),
            Self::BufferPop => ("niron_buffer_pop", &[Buffer], Integer),
            Self::BufferEmpty => ("niron_buffer_empty", &[Buffer], Integer),
            Self::BufferDrop => ("niron_buffer_drop", &[Buffer], Void),
            Self::FileRead => ("niron_file_read", &[Text, Buffer], Integer),
            Self::FileWrite => ("niron_file_write", &[Text, Buffer], Integer),
            Self::PrintFileStatus => ("niron_print_file_status", &[Integer], Void),
            Self::FloatPrint => ("niron_print_float", &[Float64], Void),
            Self::TextRetain => ("niron_text_retain", &[Text], Void),
            Self::TextDrop => ("niron_text_drop", &[Text], Void),
            Self::TextConcat => ("niron_text_concat", &[Text, Text], Text),
            Self::TextLength => ("niron_text_length", &[Text], Integer),
            Self::TextBytes => ("niron_text_bytes", &[Text], Integer),
            Self::BufferLength => ("niron_buffer_length", &[Buffer], Integer),
            Self::ListNew => ("niron_list_new", &[], IntList),
            Self::ListPush => ("niron_list_push", &[IntList, Integer], Void),
            Self::ListPop => ("niron_list_pop", &[IntList], Integer),
            Self::ListGet => ("niron_list_get", &[IntList, Integer], Integer),
            Self::ListSet => ("niron_list_set", &[IntList, Integer, Integer], Void),
            Self::ListLength => ("niron_list_length", &[IntList], Integer),
            Self::ListDrop => ("niron_list_drop", &[IntList], Void),
            Self::Assert => ("niron_assert", &[Integer], Void),
            Self::FloatToInteger => ("niron_float_to_integer", &[Float64], Integer),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub enum Optimization {
    #[default]
    None,
    Speed,
    Size,
}

impl Optimization {
    fn setting(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Speed => "speed",
            Self::Size => "speed_and_size",
        }
    }
}

pub fn object(
    program: &Program,
    entry: usize,
    target: Target,
    optimization: Optimization,
) -> BackendResult<Vec<u8>> {
    let triple = Triple::from_str(target.triple()).map_err(|error| error.to_string())?;
    let mut flags = settings::builder();
    flags.set("opt_level", optimization.setting())?;
    let isa = isa::lookup(triple)?.finish(settings::Flags::new(flags))?;
    let mut module = ObjectModule::new(ObjectBuilder::new(isa, "niron", default_libcall_names())?);
    let pointer = module.target_config().pointer_type();
    let mut ids = Vec::new();

    for (index, function) in program.functions.iter().enumerate() {
        let (name, linkage) = match &function.body {
            FunctionBody::External(name) => (name.clone(), Linkage::Import),
            FunctionBody::Defined(_) if index == entry => {
                ("niron_entry".to_owned(), Linkage::Export)
            }
            FunctionBody::Defined(_) => (format!("niron_function_{index}"), Linkage::Local),
        };
        let mut signature = module.make_signature();
        if matches!(function.result, Type::Record(_)) {
            signature.params.push(AbiParam::new(pointer));
        }
        signature.params.extend(
            function
                .parameters
                .iter()
                .map(|&ty| AbiParam::new(value_type(ty, pointer))),
        );
        if function.result != Type::Void && !matches!(function.result, Type::Record(_)) {
            signature
                .returns
                .push(AbiParam::new(value_type(function.result, pointer)));
        }
        ids.push(module.declare_function(&name, linkage, &signature)?);
    }

    let mut runtime = Vec::new();
    for function in Runtime::ALL {
        let (name, arguments, result) = function.declaration();
        let mut signature = module.make_signature();
        signature.params.extend(
            arguments
                .iter()
                .map(|&ty| AbiParam::new(value_type(ty, pointer))),
        );
        if result != Type::Void {
            signature
                .returns
                .push(AbiParam::new(value_type(result, pointer)));
        }
        runtime.push(module.declare_function(name, Linkage::Import, &signature)?);
    }

    let mut context = module.make_context();
    let mut builder_context = FunctionBuilderContext::new();
    let mut strings = HashMap::new();
    for (index, function) in program.functions.iter().enumerate() {
        let FunctionBody::Defined(body) = &function.body else {
            continue;
        };
        let id = ids[index];
        let declaration = module.declarations().get_function_decl(id);
        context.func.signature = declaration.signature.clone();
        context.func.name = cranelift_codegen::ir::UserFuncName::user(0, id.as_u32());

        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let entry = builder.create_block();
        builder.append_block_params_for_function_params(entry);
        builder.switch_to_block(entry);
        let variables: Vec<_> = function
            .locals
            .iter()
            .map(|&ty| builder.declare_var(value_type(ty, pointer)))
            .collect();
        let return_area =
            matches!(function.result, Type::Record(_)).then(|| builder.block_params(entry)[0]);
        for (index, variable) in variables.iter().take(function.parameters.len()).enumerate() {
            let value = builder.block_params(entry)[index + usize::from(return_area.is_some())];
            builder.def_var(*variable, value);
        }
        for (&variable, &ty) in variables
            .iter()
            .zip(&function.locals)
            .skip(function.parameters.len())
        {
            if let Type::Record(id) = ty {
                let address = record_slot(&mut builder, pointer, &program.records[id]);
                builder.def_var(variable, address);
            }
        }
        let mut generator = Generator {
            builder,
            module: &mut module,
            variables,
            active_owners: function
                .parameters
                .iter()
                .enumerate()
                .filter_map(|(id, &ty)| {
                    (ty.needs_drop() && !function.borrowed_parameters.contains(&id))
                        .then_some((id, ty))
                })
                .collect(),
            functions: &ids,
            records: &program.records,
            return_area,
            runtime: &runtime,
            strings: &mut strings,
            loops: Vec::new(),
        };
        generator.block(body)?;
        if !body.returns {
            generator.drop_owners(0);
            generator.builder.ins().return_(&[]);
        }
        generator.builder.seal_all_blocks();
        generator.builder.finalize();
        define(&mut module, id, &mut context)?;
    }
    Ok(module.finish().emit()?)
}

fn define(module: &mut ObjectModule, id: FuncId, context: &mut Context) -> BackendResult<()> {
    module.define_function(id, context)?;
    module.clear_context(context);
    Ok(())
}

fn record_slot(
    builder: &mut FunctionBuilder<'_>,
    pointer: MachineType,
    record: &RecordLayout,
) -> Value {
    let slot = builder.create_sized_stack_slot(StackSlotData::new(
        StackSlotKind::ExplicitSlot,
        record.size as u32,
        record.alignment.trailing_zeros() as u8,
    ));
    builder.ins().stack_addr(pointer, slot, 0)
}

struct LoopTargets {
    next: MachineBlock,
    exit: MachineBlock,
    owners: usize,
    continued: bool,
}

struct Generator<'a, 'ir> {
    builder: FunctionBuilder<'ir>,
    module: &'a mut ObjectModule,
    variables: Vec<Variable>,
    active_owners: Vec<(usize, Type)>,
    functions: &'a [FuncId],
    records: &'a [RecordLayout],
    return_area: Option<Value>,
    runtime: &'a [FuncId],
    strings: &'a mut HashMap<String, DataId>,
    loops: Vec<LoopTargets>,
}

impl Generator<'_, '_> {
    fn block(&mut self, block: &Block) -> BackendResult<()> {
        let scope = self.active_owners.len();
        for statement in &block.statements {
            match statement {
                Statement::Store(local, value) => {
                    let saved = self.value(value)?;
                    self.builder.def_var(self.variables[*local], saved);
                }
                Statement::StoreField(local, offset, value) => {
                    let saved = self.value(value)?;
                    let address = self.builder.use_var(self.variables[*local]);
                    self.drop_field(value.ty, address, *offset);
                    self.store_field(value.ty, saved, address, *offset);
                }
                Statement::Own(local, value) => {
                    let saved = self.value(value)?;
                    self.bind_owner(*local, value.ty, saved);
                    self.active_owners.push((*local, value.ty));
                }
                Statement::Replace(local, value) => {
                    let saved = self.value(value)?;
                    self.drop_owner(*local, value.ty);
                    self.bind_owner(*local, value.ty, saved);
                }
                Statement::Call(call) => {
                    if let Some(value) = self.expression(call)? {
                        self.drop_temporary(call.ty, value);
                    }
                }
                Statement::If { condition, yes, no } => {
                    let condition = self.value(condition)?;
                    let yes_block = self.builder.create_block();
                    let no_block = no.as_ref().map(|_| self.builder.create_block());
                    let join = (!yes.returns || no.as_ref().is_none_or(|block| !block.returns))
                        .then(|| self.builder.create_block());
                    let no_target = no_block
                        .or(join)
                        .expect("a branch always has a destination");
                    self.builder
                        .ins()
                        .brif(condition, yes_block, &[], no_target, &[]);
                    self.builder.switch_to_block(yes_block);
                    self.block(yes)?;
                    if !yes.returns {
                        self.builder
                            .ins()
                            .jump(join.expect("fallthrough has a join"), &[]);
                    }
                    if let (Some(no), Some(no_block)) = (no, no_block) {
                        self.builder.switch_to_block(no_block);
                        self.block(no)?;
                        if !no.returns {
                            self.builder
                                .ins()
                                .jump(join.expect("fallthrough has a join"), &[]);
                        }
                    }
                    if let Some(join) = join {
                        self.builder.switch_to_block(join);
                    }
                }
                Statement::While { condition, body } => {
                    let header = self.builder.create_block();
                    let body_block = self.builder.create_block();
                    let exit = self.builder.create_block();
                    self.builder.ins().jump(header, &[]);
                    self.builder.switch_to_block(header);
                    let condition = self.value(condition)?;
                    self.builder
                        .ins()
                        .brif(condition, body_block, &[], exit, &[]);
                    self.builder.switch_to_block(body_block);
                    self.loops.push(LoopTargets {
                        next: header,
                        exit,
                        owners: self.active_owners.len(),
                        continued: false,
                    });
                    self.block(body)?;
                    self.loops.pop();
                    if !body.returns {
                        self.builder.ins().jump(header, &[]);
                    }
                    self.builder.switch_to_block(exit);
                }
                Statement::For {
                    local,
                    start,
                    end,
                    body,
                } => {
                    let start = self.value(start)?;
                    let end = self.value(end)?;
                    let counter = self.variables[*local];
                    self.builder.def_var(counter, start);
                    let header = self.builder.create_block();
                    let body_block = self.builder.create_block();
                    let step = self.builder.create_block();
                    let exit = self.builder.create_block();
                    self.builder.ins().jump(header, &[]);
                    self.builder.switch_to_block(header);
                    let index = self.builder.use_var(counter);
                    let condition = self.builder.ins().icmp(IntCC::SignedLessThan, index, end);
                    self.builder
                        .ins()
                        .brif(condition, body_block, &[], exit, &[]);
                    self.builder.switch_to_block(body_block);
                    self.loops.push(LoopTargets {
                        next: step,
                        exit,
                        owners: self.active_owners.len(),
                        continued: false,
                    });
                    self.block(body)?;
                    let targets = self.loops.pop().expect("a range has loop targets");
                    if !body.returns {
                        self.builder.ins().jump(step, &[]);
                    }
                    if !body.returns || targets.continued {
                        self.builder.switch_to_block(step);
                        let index = self.builder.use_var(counter);
                        // The immutable counter is strictly below end, so increment cannot overflow.
                        let next = self.builder.ins().iadd_imm(index, 1);
                        self.builder.def_var(counter, next);
                        self.builder.ins().jump(header, &[]);
                    }
                    self.builder.switch_to_block(exit);
                }
                Statement::Break | Statement::Continue => {
                    let targets = self.loops.last_mut().expect("loop control was checked");
                    let target = if matches!(statement, Statement::Continue) {
                        targets.continued = true;
                        targets.next
                    } else {
                        targets.exit
                    };
                    let owners = targets.owners;
                    self.drop_owners(owners);
                    self.builder.ins().jump(target, &[]);
                }
                Statement::Return(value) => {
                    if let Some(value) = value {
                        let saved = self.value(value)?;
                        if let Type::Record(id) = value.ty {
                            let destination = self.return_area.expect("record return area");
                            self.copy_record(id, saved, destination);
                            self.drop_owners(0);
                            self.builder.ins().return_(&[]);
                        } else {
                            self.drop_owners(0);
                            self.builder.ins().return_(&[saved]);
                        }
                    } else {
                        self.drop_owners(0);
                        self.builder.ins().return_(&[]);
                    }
                }
            }
        }
        if !block.returns {
            self.drop_owners(scope);
        }
        self.active_owners.truncate(scope);
        Ok(())
    }

    // Transfer the owned leaves of a temporary into uninitialized storage.
    // The source slot is not an owner after this operation.
    fn copy_record(&mut self, id: usize, source: Value, destination: Value) {
        let pointer = self.module.target_config().pointer_type();
        for &(ty, offset) in &self.records[id].leaves {
            let value = self.builder.ins().load(
                value_type(ty, pointer),
                MemFlags::new(),
                source,
                offset as i32,
            );
            self.builder
                .ins()
                .store(MemFlags::new(), value, destination, offset as i32);
        }
    }

    fn bind_owner(&mut self, local: usize, ty: Type, value: Value) {
        let variable = self.variables[local];
        if let Type::Record(id) = ty {
            let destination = self.builder.use_var(variable);
            self.copy_record(id, value, destination);
        } else {
            self.builder.def_var(variable, value);
        }
    }

    fn record_texts(&mut self, id: usize, address: Value, routine: Runtime) {
        let pointer = self.module.target_config().pointer_type();
        for &(ty, offset) in self.records[id].leaves.iter().rev() {
            if ty == Type::Text {
                let text =
                    self.builder
                        .ins()
                        .load(pointer, MemFlags::new(), address, offset as i32);
                self.call(self.runtime[routine as usize], &[text]);
            }
        }
    }

    fn drop_record(&mut self, id: usize, address: Value) {
        let pointer = self.module.target_config().pointer_type();
        for &(ty, offset) in self.records[id].leaves.iter().rev() {
            let routine = match ty {
                Type::Text => Runtime::TextDrop,
                Type::Buffer => Runtime::BufferDrop,
                Type::IntList => Runtime::ListDrop,
                _ => continue,
            };
            let value = self.builder.ins().load(
                pointer,
                MemFlags::new(),
                address,
                offset as i32,
            );
            self.call(self.runtime[routine as usize], &[value]);
        }
    }

    fn move_record(&mut self, id: usize, source: Value) -> Value {
        let pointer = self.module.target_config().pointer_type();
        let destination = record_slot(&mut self.builder, pointer, &self.records[id]);
        self.copy_record(id, source, destination);
        let empty = self.builder.ins().iconst(pointer, 0);
        for &(ty, offset) in &self.records[id].leaves {
            if ty.needs_drop() {
                self.builder
                    .ins()
                    .store(MemFlags::new(), empty, source, offset as i32);
            }
        }
        destination
    }

    fn clone_record(&mut self, id: usize, source: Value) -> Value {
        let pointer = self.module.target_config().pointer_type();
        let destination = record_slot(&mut self.builder, pointer, &self.records[id]);
        self.copy_record(id, source, destination);
        self.record_texts(id, destination, Runtime::TextRetain);
        destination
    }

    fn drop_field(&mut self, ty: Type, address: Value, offset: u64) {
        match ty {
            Type::Record(id) => {
                let field = self.builder.ins().iadd_imm(address, offset as i64);
                self.drop_record(id, field);
            }
            Type::Text | Type::Buffer | Type::IntList => {
                let pointer = self.module.target_config().pointer_type();
                let value =
                    self.builder
                        .ins()
                        .load(pointer, MemFlags::new(), address, offset as i32);
                let routine = match ty {
                    Type::Text => Runtime::TextDrop,
                    Type::Buffer => Runtime::BufferDrop,
                    Type::IntList => Runtime::ListDrop,
                    _ => unreachable!(),
                };
                self.call(self.runtime[routine as usize], &[value]);
            }
            _ => {}
        }
    }

    fn store_field(&mut self, ty: Type, value: Value, address: Value, offset: u64) {
        if let Type::Record(id) = ty {
            let destination = self.builder.ins().iadd_imm(address, offset as i64);
            self.copy_record(id, value, destination);
        } else {
            self.builder
                .ins()
                .store(MemFlags::new(), value, address, offset as i32);
        }
    }

    fn drop_owners(&mut self, from: usize) {
        for index in (from..self.active_owners.len()).rev() {
            let (local, ty) = self.active_owners[index];
            self.drop_owner(local, ty);
        }
    }

    fn drop_owner(&mut self, local: usize, ty: Type) {
        let value = self.builder.use_var(self.variables[local]);
        if let Type::Record(id) = ty {
            self.drop_record(id, value);
            return;
        }
        // The drop routines accept the null value left behind by a move.
        let routine = match ty {
            Type::Buffer => Runtime::BufferDrop,
            Type::IntList => Runtime::ListDrop,
            Type::Text => Runtime::TextDrop,
            _ => unreachable!("only owning slots are registered"),
        };
        self.call(self.runtime[routine as usize], &[value]);
    }

    fn drop_temporary(&mut self, ty: Type, value: Value) {
        match ty {
            Type::Text => {
                self.call(self.runtime[Runtime::TextDrop as usize], &[value]);
            }
            Type::Record(id) => self.drop_record(id, value),
            _ => {}
        }
    }

    fn value(&mut self, expression: &Expression) -> BackendResult<Value> {
        Ok(self
            .expression(expression)?
            .expect("the checker requires a value"))
    }

    fn expression(&mut self, expression: &Expression) -> BackendResult<Option<Value>> {
        let value = match &expression.kind {
            Expr::Integer(value) => self.builder.ins().iconst(I64, *value),
            Expr::Float(value) => self.builder.ins().f64const(*value),
            Expr::Boolean(value) => self.builder.ins().iconst(I8, i64::from(*value)),
            Expr::FileStatus(value) => self.builder.ins().iconst(I8, i64::from(*value as u8)),
            Expr::Text(value) => self.text(value)?,
            Expr::Local(id) => {
                let value = self.builder.use_var(self.variables[*id]);
                match expression.ty {
                    Type::Record(record) => self.clone_record(record, value),
                    Type::Text => {
                        self.call(self.runtime[Runtime::TextRetain as usize], &[value]);
                        value
                    }
                    _ => value,
                }
            }
            Expr::RecordNew(id, fields) => {
                let pointer = self.module.target_config().pointer_type();
                let address = record_slot(&mut self.builder, pointer, &self.records[*id]);
                for (index, expression) in fields.iter().enumerate() {
                    let value = self.value(expression)?;
                    let offset = self.records[*id].fields[index].offset;
                    self.store_field(expression.ty, value, address, offset);
                }
                address
            }
            Expr::RecordField(local, offset) => {
                let address = self.builder.use_var(self.variables[*local]);
                if let Type::Record(id) = expression.ty {
                    let source = self.builder.ins().iadd_imm(address, *offset as i64);
                    self.clone_record(id, source)
                } else {
                    let pointer = self.module.target_config().pointer_type();
                    let value = self.builder.ins().load(
                        value_type(expression.ty, pointer),
                        MemFlags::new(),
                        address,
                        *offset as i32,
                    );
                    if expression.ty == Type::Text {
                        self.call(self.runtime[Runtime::TextRetain as usize], &[value]);
                    }
                    value
                }
            }
            Expr::Borrow(id) => self.builder.use_var(self.variables[*id]),
            Expr::BorrowField(local, offset) => {
                let address = self.builder.use_var(self.variables[*local]);
                if matches!(expression.ty, Type::Record(_)) {
                    self.builder.ins().iadd_imm(address, *offset as i64)
                } else {
                    let pointer = self.module.target_config().pointer_type();
                    self.builder
                        .ins()
                        .load(pointer, MemFlags::new(), address, *offset as i32)
                }
            }
            Expr::NewBuffer => self.runtime_value(Runtime::BufferNew, &[]),
            Expr::NewList => self.runtime_value(Runtime::ListNew, &[]),
            Expr::Move(id) => {
                let slot = self.variables[*id];
                let value = self.builder.use_var(slot);
                if let Type::Record(record) = expression.ty {
                    return Ok(Some(self.move_record(record, value)));
                }
                let pointer = self.module.target_config().pointer_type();
                // A moved slot holds no allocation, even on a path merged later.
                let empty = self.builder.ins().iconst(pointer, 0);
                self.builder.def_var(slot, empty);
                value
            }
            Expr::Call(id, arguments) => {
                let mut arguments = arguments
                    .iter()
                    .map(|arg| self.value(arg))
                    .collect::<BackendResult<Vec<_>>>()?;
                if let Type::Record(record) = expression.ty {
                    let pointer = self.module.target_config().pointer_type();
                    let address = record_slot(&mut self.builder, pointer, &self.records[record]);
                    arguments.insert(0, address);
                    self.call(self.functions[*id], &arguments);
                    return Ok(Some(address));
                }
                return Ok(self.call(self.functions[*id], &arguments));
            }
            Expr::Print(value) => {
                let routine = match value.ty {
                    Type::Integer => Runtime::PrintInteger,
                    Type::Float64 => Runtime::FloatPrint,
                    Type::Boolean => Runtime::PrintBoolean,
                    Type::Text => Runtime::PrintText,
                    Type::FileStatus => Runtime::PrintFileStatus,
                    Type::Void | Type::Buffer | Type::IntList | Type::Record(_) => {
                        unreachable!("the checker requires a printable value")
                    }
                };
                let printed = self.value(value)?;
                let printed = if matches!(value.ty, Type::Boolean | Type::FileStatus) {
                    self.builder.ins().uextend(I64, printed)
                } else {
                    printed
                };
                self.call(self.runtime[routine as usize], &[printed]);
                self.drop_temporary(value.ty, printed);
                return Ok(None);
            }
            Expr::BufferPush(local, value) => {
                let owner = self.builder.use_var(self.variables[*local]);
                let value = self.value(value)?;
                return Ok(self.call(self.runtime[Runtime::BufferPush as usize], &[owner, value]));
            }
            Expr::BufferPop(local) => {
                let owner = self.builder.use_var(self.variables[*local]);
                self.runtime_value(Runtime::BufferPop, &[owner])
            }
            Expr::BufferEmpty(local) => {
                let owner = self.builder.use_var(self.variables[*local]);
                self.runtime_byte(Runtime::BufferEmpty, &[owner])
            }
            Expr::File(operation, path, local) => {
                let path = self.value(path)?;
                let owner = self.builder.use_var(self.variables[*local]);
                let routine = match operation {
                    FileOperation::Read => Runtime::FileRead,
                    FileOperation::Write => Runtime::FileWrite,
                };
                let status = self.runtime_byte(routine, &[path, owner]);
                self.drop_temporary(Type::Text, path);
                status
            }
            Expr::List(operation, local, arguments) => {
                let mut values = Vec::with_capacity(arguments.len() + 1);
                values.push(self.builder.use_var(self.variables[*local]));
                for argument in arguments {
                    values.push(self.value(argument)?);
                }
                let routine = match operation {
                    ListOperation::Push => Runtime::ListPush,
                    ListOperation::Pop => Runtime::ListPop,
                    ListOperation::Get => Runtime::ListGet,
                    ListOperation::Set => Runtime::ListSet,
                };
                return Ok(self.call(self.runtime[routine as usize], &values));
            }
            Expr::Length(kind, argument) => {
                let value = self.value(argument)?;
                let routine = match kind {
                    LengthKind::Text => Runtime::TextLength,
                    LengthKind::TextBytes => Runtime::TextBytes,
                    LengthKind::Buffer => Runtime::BufferLength,
                    LengthKind::IntList => Runtime::ListLength,
                };
                let result = self.runtime_value(routine, &[value]);
                self.drop_temporary(argument.ty, value);
                result
            }
            Expr::Assert(condition) => {
                let condition = self.value(condition)?;
                let condition = self.builder.ins().uextend(I64, condition);
                self.call(self.runtime[Runtime::Assert as usize], &[condition]);
                return Ok(None);
            }
            Expr::Convert(argument) => {
                let value = self.value(argument)?;
                if expression.ty == Type::Float64 {
                    self.builder.ins().fcvt_from_sint(F64, value)
                } else {
                    self.runtime_value(Runtime::FloatToInteger, &[value])
                }
            }
            Expr::Negate(value) => {
                let value = self.value(value)?;
                if expression.ty == Type::Float64 {
                    self.builder.ins().fneg(value)
                } else {
                    self.runtime_value(Runtime::Neg, &[value])
                }
            }
            Expr::Binary(operator, left, right) => {
                let left_value = self.value(left)?;
                let right_value = self.value(right)?;
                self.binary(*operator, left.ty, left_value, right_value)
            }
        };
        Ok(Some(value))
    }

    fn call(&mut self, id: FuncId, arguments: &[Value]) -> Option<Value> {
        let callee = self.module.declare_func_in_func(id, self.builder.func);
        let call = self.builder.ins().call(callee, arguments);
        self.builder.inst_results(call).first().copied()
    }

    fn runtime_value(&mut self, routine: Runtime, arguments: &[Value]) -> Value {
        self.call(self.runtime[routine as usize], arguments)
            .expect("this runtime routine returns a value")
    }

    fn runtime_byte(&mut self, routine: Runtime, arguments: &[Value]) -> Value {
        let result = self.runtime_value(routine, arguments);
        self.builder.ins().ireduce(I8, result)
    }

    fn binary(&mut self, operator: Operator, ty: Type, left: Value, right: Value) -> Value {
        use Operator::*;
        if ty == Type::Float64 {
            return match operator {
                Add => self.builder.ins().fadd(left, right),
                Sub => self.builder.ins().fsub(left, right),
                Mul => self.builder.ins().fmul(left, right),
                Div => self.builder.ins().fdiv(left, right),
                Eq => self.builder.ins().fcmp(FloatCC::Equal, left, right),
                Ne => self.builder.ins().fcmp(FloatCC::NotEqual, left, right),
                Lt => self.builder.ins().fcmp(FloatCC::LessThan, left, right),
                Le => self
                    .builder
                    .ins()
                    .fcmp(FloatCC::LessThanOrEqual, left, right),
                Gt => self.builder.ins().fcmp(FloatCC::GreaterThan, left, right),
                Ge => self
                    .builder
                    .ins()
                    .fcmp(FloatCC::GreaterThanOrEqual, left, right),
                _ => unreachable!("the checker validates Float64 operators"),
            };
        }
        if ty == Type::Text {
            let value = if operator == Add {
                self.runtime_value(Runtime::TextConcat, &[left, right])
            } else {
                let equal = self.runtime_byte(Runtime::TextEquals, &[left, right]);
                if operator == Eq {
                    equal
                } else {
                    self.builder.ins().bxor_imm(equal, 1)
                }
            };
            self.drop_temporary(ty, right);
            self.drop_temporary(ty, left);
            return value;
        }
        let routine = match operator {
            Add => Some(Runtime::Add),
            Sub => Some(Runtime::Sub),
            Mul => Some(Runtime::Mul),
            Div => Some(Runtime::Div),
            Rem => Some(Runtime::Rem),
            _ => None,
        };
        if let Some(routine) = routine {
            return self.runtime_value(routine, &[left, right]);
        }
        let condition = match operator {
            Eq => IntCC::Equal,
            Ne => IntCC::NotEqual,
            Lt => IntCC::SignedLessThan,
            Le => IntCC::SignedLessThanOrEqual,
            Gt => IntCC::SignedGreaterThan,
            Ge => IntCC::SignedGreaterThanOrEqual,
            _ => unreachable!("only comparisons reach this match"),
        };
        self.builder.ins().icmp(condition, left, right)
    }

    fn text(&mut self, value: &str) -> BackendResult<Value> {
        let id = if let Some(&id) = self.strings.get(value) {
            id
        } else {
            let name = format!("niron_text_{}", self.strings.len());
            let id = self
                .module
                .declare_data(&name, Linkage::Local, false, false)?;
            let mut data = DataDescription::new();
            // A zero reference count marks the literal as static.
            let mut bytes = 0_u64.to_le_bytes().to_vec();
            bytes.extend_from_slice(&(value.len() as u64).to_le_bytes());
            bytes.extend_from_slice(value.as_bytes());
            data.define(bytes.into_boxed_slice());
            data.set_align(8);
            self.module.define_data(id, &data)?;
            self.strings.insert(value.to_owned(), id);
            id
        };
        let address = self.module.declare_data_in_func(id, self.builder.func);
        let pointer = self.module.target_config().pointer_type();
        Ok(self.builder.ins().global_value(pointer, address))
    }
}
