use super::model::AllocationView;
use regalloc2::{Block, Function, Inst, InstRange, Operand, PRegSet, RegClass, VReg};

impl Function for AllocationView<'_> {
    fn num_insts(&self) -> usize {
        self.instructions.len()
    }

    fn num_blocks(&self) -> usize {
        self.blocks.len()
    }

    fn entry_block(&self) -> Block {
        Block::new(0)
    }

    fn block_insns(&self, block: Block) -> InstRange {
        let data = &self.blocks[block.index()];
        InstRange::new(
            Inst::new(data.first_instruction),
            Inst::new(data.first_instruction + data.instruction_count),
        )
    }

    fn block_succs(&self, block: Block) -> &[Block] {
        &self.blocks[block.index()].successors
    }

    fn block_preds(&self, block: Block) -> &[Block] {
        &self.blocks[block.index()].predecessors
    }

    fn block_params(&self, block: Block) -> &[VReg] {
        &self.blocks[block.index()].parameters
    }

    fn is_ret(&self, instruction: Inst) -> bool {
        self.instructions[instruction.index()].ret
    }

    fn is_branch(&self, instruction: Inst) -> bool {
        self.instructions[instruction.index()].branch
    }

    fn branch_blockparams(&self, block: Block, _instruction: Inst, successor: usize) -> &[VReg] {
        &self.blocks[block.index()].branch_arguments[successor]
    }

    fn inst_operands(&self, instruction: Inst) -> &[Operand] {
        &self.instructions[instruction.index()].operands
    }

    fn inst_clobbers(&self, instruction: Inst) -> PRegSet {
        self.instructions[instruction.index()].clobbers
    }

    fn num_vregs(&self) -> usize {
        self.num_vregs
    }

    fn debug_value_labels(&self) -> &[(VReg, Inst, Inst, u32)] {
        &self.debug_value_labels
    }

    fn spillslot_size(&self, class: RegClass) -> usize {
        match class {
            RegClass::Int | RegClass::Float => 1,
            RegClass::Vector => 2,
        }
    }
}
