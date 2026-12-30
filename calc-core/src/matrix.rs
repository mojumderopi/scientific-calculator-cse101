//! Matrices of exact values, so determinants and inverses come out as fractions.

use crate::CalcError;
use crate::value::Value;

type Result<T> = std::result::Result<T, CalcError>;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    /// Row by row.
    pub cells: Vec<Value>,
}

impl Matrix {
    pub fn new(cells: Vec<Value>, cols: usize) -> Result<Matrix> {
        if cols == 0 || cells.is_empty() || cells.len() % cols != 0 {
            return Err(CalcError::new("The matrix is not a full rectangle"));
        }
        Ok(Matrix {
            rows: cells.len() / cols,
            cols,
            cells,
        })
    }

    fn build(rows: usize, cols: usize, f: impl Fn(usize, usize) -> Result<Value>) -> Result<Matrix> {
        let cells = (0..rows * cols)
            .map(|i| f(i / cols, i % cols))
            .collect::<Result<_>>()?;
        Ok(Matrix { rows, cols, cells })
    }

    fn at(&self, row: usize, col: usize) -> Value {
        self.cells[row * self.cols + col].clone()
    }

    fn same_size(&self, other: &Matrix) -> Result<()> {
        if (self.rows, self.cols) == (other.rows, other.cols) {
            Ok(())
        } else {
            Err(CalcError::new("Both matrices must have the same size"))
        }
    }

    fn square(&self) -> Result<()> {
        if self.rows == self.cols {
            Ok(())
        } else {
            Err(CalcError::new("The matrix must be square"))
        }
    }

    pub fn add(&self, other: &Matrix) -> Result<Matrix> {
        self.same_size(other)?;
        Matrix::build(self.rows, self.cols, |i, j| self.at(i, j).add(other.at(i, j)))
    }

    pub fn sub(&self, other: &Matrix) -> Result<Matrix> {
        self.same_size(other)?;
        Matrix::build(self.rows, self.cols, |i, j| self.at(i, j).sub(other.at(i, j)))
    }

    pub fn mul(&self, other: &Matrix) -> Result<Matrix> {
        if self.cols != other.rows {
            return Err(CalcError::new(
                "The first matrix needs as many columns as the second has rows",
            ));
        }
        Matrix::build(self.rows, other.cols, |i, j| {
            (0..self.cols).try_fold(Value::default(), |sum, k| {
                sum.add(self.at(i, k).mul(other.at(k, j))?)
            })
        })
    }

    pub fn transpose(&self) -> Matrix {
        Matrix::build(self.cols, self.rows, |i, j| Ok(self.at(j, i))).expect("only copies cells")
    }

    /// Reduced row echelon form, the pivot columns, and the determinant of a square matrix.
    fn reduce(&self) -> Result<(Matrix, Vec<usize>, Value)> {
        let mut m = self.clone();
        let mut pivots = Vec::new();
        let mut determinant = Value::integer(1);
        for col in 0..m.cols {
            let row = pivots.len();
            let size = |i: &usize| m.at(*i, col).to_f64().abs();
            let best = (row..m.rows)
                .filter(|&i| !m.at(i, col).is_zero())
                .max_by(|i, j| size(i).total_cmp(&size(j)));
            let Some(best) = best else {
                determinant = Value::default();
                continue;
            };
            if best != row {
                for j in 0..m.cols {
                    m.cells.swap(row * m.cols + j, best * m.cols + j);
                }
                determinant = determinant.neg();
            }
            let pivot = m.at(row, col);
            determinant = determinant.mul(pivot.clone())?;
            let inverse = pivot.inv()?;
            for j in 0..m.cols {
                m.cells[row * m.cols + j] = m.at(row, j).mul(inverse.clone())?;
            }
            for i in (0..m.rows).filter(|&i| i != row) {
                let factor = m.at(i, col);
                for j in 0..m.cols {
                    m.cells[i * m.cols + j] =
                        m.at(i, j).sub(factor.clone().mul(m.at(row, j))?)?;
                }
                m.cells[i * m.cols + col] = Value::default();
            }
            pivots.push(col);
        }
        Ok((m, pivots, determinant))
    }

    pub fn rref(&self) -> Result<Matrix> {
        Ok(self.reduce()?.0)
    }

    pub fn determinant(&self) -> Result<Value> {
        self.square()?;
        Ok(self.reduce()?.2)
    }

    pub fn inverse(&self) -> Result<Matrix> {
        self.square()?;
        let n = self.rows;
        let wide = Matrix::build(n, 2 * n, |i, j| {
            Ok(match j < n {
                true => self.at(i, j),
                false => Value::integer((i == j - n) as i64),
            })
        })?;
        let (reduced, pivots, _) = wide.reduce()?;
        if pivots[n - 1] != n - 1 {
            return Err(CalcError::new("No inverse: the determinant is 0"));
        }
        Matrix::build(n, n, |i, j| Ok(reduced.at(i, j + n)))
    }
}

/// Solves simultaneous equations; each row holds the coefficients and then the right side.
pub fn solve_linear(equations: &Matrix) -> Result<Vec<Value>> {
    let unknowns = equations.cols - 1;
    let (reduced, pivots, _) = equations.reduce()?;
    if pivots.contains(&unknowns) {
        return Err(CalcError::new("No solution: the equations contradict each other"));
    }
    if pivots.len() < unknowns {
        return Err(CalcError::new("Infinitely many solutions"));
    }
    Ok((0..unknowns).map(|i| reduced.at(i, unknowns)).collect())
}
