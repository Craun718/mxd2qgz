use super::{CONVERTER_OPTION, ConverterProperties10_1, read_converter_option};
use crate::layers::image_server_rules::RASTER_FUNCTION_TEMPLATE_ARGUMENTS;
use crate::objects::property_set::PROPERTY_SET_CLASS_ID;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1};
use crate::stream::reader::Reader;

#[test]
fn converter_option_reads_native_raster_template_properties() {
    use crate::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};

    for nonempty in [false, true] {
        // 10.1 原生 ObjectStream 的对象头、版本、默认 LONG 与模板属性集。
        let mut bytes = CONVERTER_OPTION.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend([1, 0, 0xff, 0xff, 0xff, 0xff]);
        bytes.extend(RASTER_FUNCTION_TEMPLATE_ARGUMENTS);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        if nonempty {
            bytes.extend(PROPERTY_SET_CLASS_ID);
            bytes.extend(2_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend(12_u32.to_le_bytes());
            bytes.extend([b'P', 0, b'r', 0, b'o', 0, b'b', 0, b'e', 0, 0, 0]);
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(42_i32.to_le_bytes());
        } else {
            bytes.extend([0; 16]);
        }
        let end = if nonempty { 96 } else { 64 };
        assert_eq!(bytes.len(), end);
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let option = read_converter_option(&mut reader, 1024, &mut refs)
            .unwrap()
            .body
            .unwrap();
        assert_eq!((option.version, option.raw_long), (1, u32::MAX));
        let Some(ConverterProperties10_1::RasterTemplate(template)) = option.properties.body else {
            panic!("应读取栅格模板属性集");
        };
        if nonempty {
            let properties = template.properties.body.unwrap();
            assert_eq!(properties.count, 1);
            assert_eq!(properties.entries[0].key, "Probe");
            assert_eq!(
                properties.entries[0].value,
                PropertyValueObjectStream10_1::Inline(PropertyValue10_1::Raw4(
                    42_i32.to_le_bytes()
                ))
            );
            assert_eq!(refs.registered_class(2), Some(PROPERTY_SET_CLASS_ID));
        } else {
            assert_eq!(template.properties.entry, ObjectEntry10_1::Null);
        }
        assert_eq!(
            refs.registered_class(1),
            Some(RASTER_FUNCTION_TEMPLATE_ARGUMENTS)
        );
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    }
}
