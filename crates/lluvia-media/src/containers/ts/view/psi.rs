use std::fmt::Debug;

use crate::containers::ts::{bits, PayloadView, TsError};

///////////////////////////////////////////////////////////////////////////////
// Program Specific Information Section Pointer
///////////////////////////////////////////////////////////////////////////////

/// TODO: parse from a PayloadView
pub struct PSIPointer {
    /// Number of bytes immediately after this field where the
    /// next PSI section starts
    pub pointer_field: u8,
}

#[repr(u8)]
#[allow(non_camel_case_types)]
#[derive(Debug)]
pub enum ProgramSpecificInformationTableId {
    ProgramAssociationSection = 0x00,
    ConditionalAccessSection = 0x01,
    TSProgramMapSection = 0x02,
    TSDescriptionSection = 0x03,
    ISO_IEC_14496_SceneDescriptionSection = 0x04,
    ISO_IEC_14496_ObjectDescriptionSection = 0x05,
    MetadataSection = 0x06,
    IPMPControlInformationSection = 0x07,
    ISO_IEC_14496_Section = 0x08,
    ISO_IEC_23001_11_GreenAccessUnitSection = 0x09,
    ISO_IEC_23001_10_QualityAccessUnitSection = 0x0A,
    ISO_IEC_23001_13_MediaOrchestrationAccessUnitSection = 0x0B,
    ISO_IEC_13818_1_Reserved(u8),
    ISO_IEC_13818_6_Reserved(u8),
    UserPrivate(u8),
    Forbidden = 0xFF,
}

impl From<u8> for ProgramSpecificInformationTableId {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::ProgramAssociationSection,
            0x01 => Self::ConditionalAccessSection,
            0x02 => Self::TSProgramMapSection,
            0x03 => Self::TSDescriptionSection,
            0x04 => Self::ISO_IEC_14496_SceneDescriptionSection,
            0x05 => Self::ISO_IEC_14496_ObjectDescriptionSection,
            0x06 => Self::MetadataSection,
            0x07 => Self::IPMPControlInformationSection,
            0x08 => Self::ISO_IEC_14496_Section,
            0x09 => Self::ISO_IEC_23001_11_GreenAccessUnitSection,
            0x0A => Self::ISO_IEC_23001_10_QualityAccessUnitSection,
            0x0B => Self::ISO_IEC_23001_13_MediaOrchestrationAccessUnitSection,
            d @ 0x0C..=0x37 => Self::ISO_IEC_13818_1_Reserved(d),
            d @ 0x38..=0x3F => Self::ISO_IEC_13818_6_Reserved(d),
            d @ 0x40..=0xFE => Self::UserPrivate(d),
            0xFF => Self::Forbidden,
        }
    }
}

///////////////////////////////////////////////////////////////////////////////
// Program Association Table
///////////////////////////////////////////////////////////////////////////////

/// Program Association Table
/// TODO: I may need more than one TS packet to decode a full PAT
///       for that, the data attribute will need to span several
///       non adjacent regions
///
///       Also, to start parsing the table, I need to start by a
///       Section pointer and validate the Payload Unit Start Indicator
///       of the packet (PUSI)
pub struct PAT {
    data: bytes::Bytes,
}

impl PAT {
    // FIXME: probably return an enum
    pub fn table_id(&self) -> ProgramSpecificInformationTableId {
        self.data[0].into()
    }

    pub fn section_syntax_indicator(&self) -> bool {
        (self.data[1] & 0b1000_0000) != 0
    }

    pub fn section_length(&self) -> u16 {
        ((self.data[1] as u16 & &0b0000_1111) << 8) | self.data[2] as u16
    }

    pub fn transport_stream_id(&self) -> u16 {
        ((self.data[3] as u16) << 8) | self.data[4] as u16
    }

    pub fn version_number(&self) -> u8 {
        ((self.data[5] & 0b0011_1110) as u8) >> 1
    }

    pub fn current_next_indicator(&self) -> bool {
        (self.data[5] & 0b0000_0001) != 0
    }

    pub fn section_number(&self) -> u8 {
        self.data[6]
    }

    pub fn last_section_number(&self) -> u8 {
        self.data[7]
    }

    pub fn association_table(&self) -> Vec<AssociationEntry> {
        let section_length = self.section_length();

        let mut output = Vec::new();

        // fisrt byte in the association table starts at index 8
        // each entry is 4 bytes long
        let n: usize = (section_length as usize - 8) / 4;

        for i in 0..n {
            let offset = 8 + i * 4;
            let program_id = bits::read_u16(&self.data, offset) & 0b_00011111_11111111;
            let associated_pid = bits::read_u16(&self.data, offset + 2) & 0b_00011111_11111111;

            if program_id == 0x0000_0000 {
                output.push(AssociationEntry::Network {
                    network_pid: associated_pid,
                });
            } else {
                output.push(AssociationEntry::ProgramMap {
                    program_id,
                    program_map_pid: associated_pid,
                });
            }
        }

        output
    }

    pub fn crc_32(&self) -> u32 {
        // TODO!
        0
    }
}

impl TryFrom<PayloadView> for PAT {
    type Error = TsError;

    fn try_from(value: PayloadView) -> Result<Self, Self::Error> {
        Ok(Self {
            // TODO: need to consider pointers (page 54, Section 2.4.4.2)
            data: value.data.slice(1..),
        })
    }
}

impl Debug for PAT {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut w = f.debug_struct("PAT");

        w.field("table_id", &self.table_id())
            .field("section_syntax_indicator", &self.section_syntax_indicator())
            .field("section_length", &self.section_length())
            .field("transport_stream_id", &self.transport_stream_id())
            .field("version_number", &self.version_number())
            .field("current_next_indicator", &self.current_next_indicator())
            .field("section_number", &self.section_number())
            .field("last_section_number", &self.last_section_number())
            .field("association_table", &self.association_table())
            .field("crc_32", &"TODO");

        w.finish()
    }
}

#[derive(Debug)]
pub enum AssociationEntry {
    Network { network_pid: u16 },
    ProgramMap { program_id: u16, program_map_pid: u16 },
}
