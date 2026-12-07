fn main() {
    let corpus = nexus_context::lab::default_corpus();
    println!("corpus len = {}", corpus.len());
    let base = nexus_context::lab::run(&corpus, nexus_context::lab::ToggleConfig::all_off());
    let a7 = nexus_context::lab::run(
        &corpus,
        nexus_context::lab::ToggleConfig::only(nexus_context::lab::PatternId::A7),
    );
    println!(
        "base tokens_out={} rt={} factors={:?}",
        base.tokens_out, base.round_trip_failures, base.factors
    );
    println!(
        "a7   tokens_out={} rt={} factors={:?}",
        a7.tokens_out, a7.round_trip_failures, a7.factors
    );
    for b in &corpus {
        let o = nexus_context::FormatArbiter::new(nexus_context::ToonLimits::desk(), 0.0)
            .with_min_block_size(1)
            .with_min_array_len(2)
            .arbitrate_or_original(b.id, &b.text);
        println!(
            "{} len={} fmt={:?} conv={} blockers={:?}",
            b.name,
            b.text.len(),
            o.format,
            o.converted,
            o.decision.blockers
        );
    }
}
