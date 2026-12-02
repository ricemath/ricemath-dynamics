//! Stateless C interface to ricemath-dynamics.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout() {
        assert_eq!(core::mem::size_of::<RmDynamicsSdof<f64>>(), 16);
        assert_eq!(core::mem::offset_of!(RmDynamicsSdof<f64>, zeta), 8);
        assert_eq!(core::mem::size_of::<RmDynamicsSdof<f32>>(), 8);
        assert_eq!(core::mem::offset_of!(RmDynamicsSdof<f32>, zeta), 4);
    }
}
