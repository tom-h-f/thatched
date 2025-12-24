pub mod ndarray;
#[derive(PartialEq, PartialOrd, Clone, Copy)]
#[repr(transparent)]
pub struct Value(f64);

#[derive(PartialEq, PartialOrd, Clone, Copy)]
#[repr(transparent)]
pub struct Gradient(f64);

#[derive(Debug, Clone)]
pub struct Network<T> {
    pub values: ndarray::Array<T>,
    gradients: Option<ndarray::Array<f64>>,
}

#[cfg(test)]
mod tests {

    use super::*;
}
