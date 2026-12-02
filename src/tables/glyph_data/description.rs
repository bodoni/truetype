//! The glyph descriptions.

use crate::Result;
use crate::tables::glyph_data::{component, point};

/// A glyph description.
#[derive(Clone, Debug)]
pub enum Record {
    /// A simple-glyph description.
    Simple(Simple),
    /// A composite-glyph description.
    Composite(Composite),
}

table! {
    @define
    /// A simple-glyph description.
    pub Simple { // Simple Glyph Table
        end_points       (Vec<u16>         ), // endPtsOfContours
        instruction_size (u16              ), // instructionLength
        instructions     (Vec<u8>          ), // instructions
        flags            (Vec<point::Flags>), // flags
        x                (Vec<i16>         ), // xCoordinates
        y                (Vec<i16>         ), // yCoordinates
    }
}

/// A composite-glyph description.
#[derive(Clone, Debug)]
pub struct Composite {
    pub components: Vec<component::Record>,
    pub instruction_size: u16,
    pub instructions: Vec<u8>,
}

impl Default for Record {
    #[inline]
    fn default() -> Self {
        Self::Simple(Simple::default())
    }
}

impl crate::walue::Read<'static> for Record {
    type Parameter = i16;

    fn read<T: crate::tape::Read>(tape: &mut T, contour_count: i16) -> Result<Self> {
        if contour_count < -1 {
            raise!("found a malformed glyph");
        }
        if contour_count >= 0 {
            return Ok(Self::Simple(tape.take_given(contour_count as usize)?));
        }
        let mut components = vec![];
        let mut component_count = 0;
        let mut has_more_components = true;
        let mut has_instructions = false;
        while has_more_components {
            components.push(tape.take::<component::Record>()?);
            has_instructions |= components[component_count].flags.has_instructions();
            has_more_components = components[component_count].flags.has_more_components();
            component_count += 1;
        }
        let instruction_size = if has_instructions {
            tape.take::<u16>()?
        } else {
            0
        };
        let instructions = tape.take_bytes(instruction_size as usize)?;
        Ok(Self::Composite(Composite {
            components,
            instruction_size,
            instructions,
        }))
    }
}

impl crate::walue::Read<'static> for Simple {
    type Parameter = usize;

    fn read<T: crate::tape::Read>(tape: &mut T, contour_count: usize) -> Result<Self> {
        macro_rules! reject(() => (raise!("found a malformed glyph description")));

        let end_points = tape.take_given::<Vec<u16>>(contour_count)?;
        for i in 1..contour_count {
            if end_points[i - 1] > end_points[i] {
                reject!();
            }
        }
        let point_count = end_points.last().map(|&i| i as usize + 1).unwrap_or(0);

        let instruction_size = tape.take()?;
        let instructions = tape.take_bytes(instruction_size as usize)?;

        let mut flags = Vec::with_capacity(point_count);
        let mut flag_count = 0;
        while flag_count < point_count {
            let flag = tape.take::<point::Flags>()?;
            if flag.is_invalid() {
                reject!();
            }
            let count = 1 + if flag.is_repeated() {
                tape.take::<u8>()? as usize
            } else {
                0
            };
            if flag_count + count > point_count {
                reject!();
            }
            for _ in 0..count {
                flags.push(flag);
            }
            flag_count += count;
        }

        macro_rules! read_coordinates(
            ($is_short:ident, $is_positive:ident, $is_same:ident) => ({
                let mut values = Vec::with_capacity(point_count);
                for i in 0..point_count {
                    let value = if flags[i].$is_short() {
                        let value = tape.take::<u8>()? as i16;
                        if flags[i].$is_positive() { value } else { -value }
                    } else {
                        if flags[i].$is_same() { 0 } else { tape.take::<i16>()? }
                    };
                    values.push(value);
                }
                values
            });
        );
        let x = read_coordinates!(is_x_short, is_x_positive, is_x_same);
        let y = read_coordinates!(is_y_short, is_y_positive, is_y_same);

        Ok(Self {
            end_points,
            instruction_size,
            instructions,
            flags,
            x,
            y,
        })
    }
}
