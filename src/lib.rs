use pyo3::prelude::*;

/// A Python module implemented in Rust.
#[pymodule]
mod pyo3_limitation {
    use pyo3::prelude::*;

    /// Formats the sum of two numbers as string.
    #[pyfunction]
    fn sum_as_string(a: usize, b: usize) -> PyResult<String> {
        Ok((a + b).to_string())
    }
}

#[pyclass]
pub struct Object {
    x: u32,
    y: u32,
}

#[pymethods]
impl Object {
    #[getter]
    fn x(&self) -> u32 {
        self.x
    }

    fn get_x(&self) -> u32 {
        self.x
    }

    #[getter]
    fn y(&self) -> u32 {
        self.y
    }

    #[pyo3(name = "get_y")]
    fn y_get(&self) -> u32 {
        self.y
    }

}
