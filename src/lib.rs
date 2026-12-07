#![forbid(unsafe_code)]
//! Craft CSS/layout grid system and column-width calculator for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GridError {
    #[error("columns must be >= 1")]
    ZeroColumns,
    #[error("span {span} exceeds columns {columns}")]
    SpanExceedsColumns { span: u32, columns: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GridSpec {
    pub columns: u32,
    pub gutter_px: f32,
    pub container_px: f32,
}

impl GridSpec {
    pub fn new(columns: u32, gutter_px: f32, container_px: f32) -> Result<Self, GridError> {
        if columns == 0 {
            return Err(GridError::ZeroColumns);
        }
        Ok(Self {
            columns,
            gutter_px,
            container_px,
        })
    }

    pub fn column_width_px(&self) -> f32 {
        let total_gutters = self.gutter_px * ((self.columns.saturating_sub(1)) as f32);
        (self.container_px - total_gutters) / (self.columns as f32)
    }

    pub fn span_width_px(&self, span: u32) -> Result<f32, GridError> {
        if span == 0 || span > self.columns {
            return Err(GridError::SpanExceedsColumns {
                span,
                columns: self.columns,
            });
        }
        Ok(self.column_width_px() * (span as f32) + self.gutter_px * ((span - 1) as f32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_column_and_span_width_aaa() {
        // Arrange
        let grid = GridSpec::new(12, 16.0, 1180.0).unwrap();

        // Act
        let col = grid.column_width_px();
        let half = grid.span_width_px(6).unwrap();

        // Assert
        assert!((col - 83.666664).abs() < 0.01);
        assert!(half > col * 6.0);
    }

    #[test]
    fn test_zero_columns_and_excess_span_fail_fast_aaa() {
        // Arrange & Act
        let zero = GridSpec::new(0, 16.0, 1000.0);
        let ok = GridSpec::new(4, 10.0, 400.0).unwrap();
        let bad_span = ok.span_width_px(5);

        // Assert
        assert_eq!(zero.err(), Some(GridError::ZeroColumns));
        assert!(matches!(
            bad_span,
            Err(GridError::SpanExceedsColumns {
                span: 5,
                columns: 4
            })
        ));
    }
}
