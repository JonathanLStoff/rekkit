use mod_api::*;

pub fn register(r: &mut dyn Registrar) {
    let key = r.block_key("thermal_foundation:signalum_block");
    r.block_part(key, SignalumSignal);
}

struct SignalumSignal;

#[mod_api::horizon_part]
impl BlockPart for SignalumSignal {
    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, _: &dyn LevelHost, event: &mut BlockSignalEvent) {
        event.signal = 15;
    }
}
