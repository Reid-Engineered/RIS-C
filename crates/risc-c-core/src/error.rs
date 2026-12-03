use thiserror::Error;

#[derive(Debug, Error, Clone)]
pub enum Error {
    #[error("invalid circuit: {0}")]
    Circuit(String),
    #[error("invalid analysis: {0}")]
    Analysis(String),
    #[error("singular or ill-conditioned matrix: {0}")]
    Singular(String),
    #[error("non-finite numerical value in {0}")]
    NonFinite(String),
    #[error(
        "Newton failed after {iterations} iterations (worst scaled residual {residual:.3e}, largest voltage update at {signal})"
    )]
    Convergence {
        iterations: usize,
        residual: f64,
        /// The node voltage that the last Newton iteration still wanted to move furthest,
        /// named as in `CompiledCircuit::signals`: `v(node)`, or `v(device#n)` for a node
        /// internal to a device. Equal updates report the first in signal order.
        ///
        /// This shows where the solver could not settle, which need not be the cause of the
        /// failure. Damping is shared by every unknown, so a healthy node that still has a
        /// very long way to travel, such as a supply of many kilovolts beside the stuck
        /// node, can have the largest update and be named instead.
        ///
        /// It is not the equation with the largest scaled residual: that ratio
        /// saturates for any unbalanced equation, including healthy ones that damping has
        /// not yet let converge.
        signal: String,
    },
    #[error("time step exhausted at t={time:.9e}: {reason}")]
    TimeStep { time: f64, reason: String },
    #[error("simulation cancelled")]
    Cancelled,
}
pub type Result<T> = std::result::Result<T, Error>;
pub(crate) fn valid(value: f64, name: &str, positive: bool) -> Result<()> {
    if !value.is_finite() || (positive && value <= 0.0) {
        Err(Error::Circuit(format!(
            "{name} must be finite{}",
            if positive { " and positive" } else { "" }
        )))
    } else {
        Ok(())
    }
}
