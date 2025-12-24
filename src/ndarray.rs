/// Dimensions and strides
#[derive(Debug, PartialEq, PartialOrd, Clone)]
#[repr(transparent)]
pub struct ArrayShape(Vec<usize>);

impl ArrayShape {
    pub fn new(dims: &[usize]) -> ArrayShape {
        Self(dims.to_vec())
    }
    pub fn total_elements(&self) -> usize {
        self.0.iter().product()
    }
    pub fn calculate_strides(&self) -> Vec<usize> {
        let mut strides = vec![1; self.0.len()];
        for i in (0..self.0.len() - 1).rev() {
            strides[i] = strides[i + 1] * self.0[i + 1];
        }
        strides
    }
}

#[derive(Debug, PartialEq, PartialOrd, Clone)]
pub struct Array<T> {
    pub data: Vec<T>,
    pub shape: ArrayShape,
}

impl<T> Array<T>
where
    T: Clone,
{
    pub fn new(dims: &[usize], val: T) -> Self {
        let shape = ArrayShape::new(dims);
        Array {
            data: vec![val; shape.total_elements()],
            shape,
        }
    }

    pub fn with_shape(shape: ArrayShape, val: T) -> Self {
        Array {
            data: vec![val; shape.total_elements()],
            shape,
        }
    }

    pub fn indicies_of(&self, i: usize) -> Vec<usize> {
        let strides = self.shape.calculate_strides();
        let mut dims = vec![i / strides[0]];
        let mut r = i % strides[0];
        for j in 1..strides.len() {
            dims.push(r / strides[j]);
            r = r % strides[j];
        }
        dims
    }
}
// TODO: std::fmt::Debug impl
//

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_elements_basic_3d() {
        let a = Array::new(&[3, 4, 5], 0.0);
        assert_eq!(60, a.shape.total_elements());
    }

    #[test]
    fn stride_calculation_works() {
        let a = Array::new(&[3, 4, 5], 0.0);
        assert_eq!(vec![20, 5, 1], a.shape.calculate_strides());
    }

    #[test]
    fn indicies_of_flat_index() {
        let a = Array::new(&[3, 4, 5], 0.0);
        assert_eq!(vec![1, 3, 2], a.indicies_of(37));
    }
}
