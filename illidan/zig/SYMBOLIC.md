# Illidan Symbolic Kernel

The symbolic kernel is the first executable interpretation of the Dual-Glaive cycle.

- Typed expression trees represent integer constants, one named variable, addition, subtraction, and multiplication.
- Left Glaive reduces an expression to a*x+b. Products containing two variable-dependent terms are rejected as nonlinear.
- Right Glaive derives an integer candidate, rejects non-integral solutions, and evaluates the candidate against the original expression before returning it.
- Kil'jaeden validation rejects unsupported nonlinear input rather than guessing.

The kernel uses exact signed 128-bit integer arithmetic and reports overflow. It does not silently use floating point. Construct nodes with makeConstant, makeVariable, and makeBinary, passing an explicit allocator. Arena allocation is suitable for expression lifetimes.

Run zig test src/root.zig. Tests cover exact reconstruction, negative coefficients, non-integral targets, nonlinear rejection, and unknown variables.

This is a bounded symbolic algebra kernel, not a general-purpose computer algebra system or an LLM.
