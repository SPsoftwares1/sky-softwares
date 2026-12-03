# Metal Catalyst Engine

## Scientific basis

A catalyst participates in a sequence of elementary reaction steps and is regenerated at the end of its catalytic cycle. It changes reaction kinetics, not thermodynamics. In heterogeneous catalysis, reactants diffuse to active sites, adsorb, react at the surface, desorb, and diffuse away. Activity is measured through turnover rate/frequency; selectivity, stability, and active-site accessibility matter alongside raw activity.

Sources:

- James A. Dumesic, George W. Huber and Michel Boudart, *Principles of Heterogeneous Catalysis* (2008), DOI: https://doi.org/10.1002/9783527610044.hetcat0001
- *Toward Benchmarking in Catalysis Science: Best Practices, Challenges, and Opportunities*, ACS Catalysis (2016), DOI: https://doi.org/10.1021/acscatal.6b00183
- European Commission Joint Research Centre, *Best Available Techniques Reference Document for the Production of Large Volume Organic Chemicals* (2017), DOI: https://doi.org/10.2760/77304

Catalysts can deactivate through poisoning, fouling/coking, sintering, phase changes, and mechanical failure. Their deactivation rate and selectivity must be measured; regeneration is catalyst- and failure-mode-specific.

## Death Knight software model

The Metal Catalyst Engine is a reusable optimization-selection layer, not a claim of infinite computation. It treats each optimization strategy as a candidate catalyst and each workload as a measured reaction.

| Catalysis concept | Software implementation |
|---|---|
| Active site | Narrow, specialized transformation |
| Activation barrier | One-time setup or preparation cost |
| Turnover frequency | Accepted outputs per elapsed second |
| Selectivity | Accepted outputs divided by attempts |
| Catalyst activity | Measured throughput |
| Poisoning / deactivation | Failed correctness, regressions, or selectivity loss |
| Regeneration | Rebuild and re-verify the strategy |
| Catalyst lifetime | Stability across repeated benchmark windows |

### Selection equation

For a trial with baseline median latency B, candidate median latency C, accepted outputs A, total attempts N, and setup cost S:

    net_savings = (B * A) - (C * N) - S
    selectivity = A / N

All latency values are nanoseconds. Rejected candidate attempts are charged, and setup cost is paid once. This is a conservative amortized comparison; it does not claim that latency alone captures every workload cost.

A candidate is eligible only if:
1. the workload has at least one attempt and nonzero elapsed time;
2. accepted outputs do not exceed attempts;
3. correctness has been verified;
4. no regression was observed;
5. selectivity meets the configured policy;
6. net savings are positive.

The selector chooses the eligible candidate with the highest positive net savings. Ties are resolved by strategy name for deterministic output.

## Integration boundary

    Workload -> baseline measurement -> candidate trial
      -> correctness/regression gates -> catalyst assessment
      -> Necropolis policy -> optional dispatch

The current crate only assesses recorded trials. It does not run candidate code, schedule jobs, change production configuration, or deploy optimizations. Necropolis remains responsible for authorization and execution.

## Perl daemon replacement

The supplied Perl loop repeatedly multiplied state by 1.7, so values grew exponentially without measuring a real workload. Its 0.001-second sleep did not make it safe from CPU use, output flooding, or floating-point overflow. The Rust engine replaces those claims with bounded, externally supplied measurements and deterministic selection. It is invoked by a caller; it does not run forever.
