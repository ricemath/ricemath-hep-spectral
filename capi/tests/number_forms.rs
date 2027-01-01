//! The `_ratio` and `_i64` forms of the C library, and the list `docs/number-forms.tsv`.
use ricemath_hep_spectral_capi::*;

/// One C call. Each result pointer of the tests is a live local and each detail pointer is null or live.
macro_rules! call {
    ($function:ident, $args:expr, $detail:expr) => {
        // SAFETY: The arguments hold live, aligned, writable locals, or a null result that the boundary rejects.
        unsafe { $function($args, $detail) }
    };
}

const LANGAUS: Langaus64 = Langaus64 {
    location: 0.0,
    width: 1.0,
    sigma: 0.5,
};

fn detail() -> Detail {
    Detail {
        kind: -1,
        name: [0; 64],
        reason: [0; 192],
        name_len: 0,
        reason_len: 0,
    }
}

#[test]
fn langaus_forms_equal_the_plain_function() {
    let mut plain = 0.0;
    let mut ratio = 0.0;
    let mut whole = 0.0;
    let a = LangausPdf64 {
        x: 2.0,
        parameters: LANGAUS,
        result: &raw mut plain,
    };
    assert_eq!(
        call!(rm_hepspectral_langaus_pdf, a, core::ptr::null_mut()),
        0
    );
    let b = LangausPdfRatio {
        x: RmRatio { num: 4, den: 2 },
        parameters: LANGAUS,
        result: &raw mut ratio,
    };
    assert_eq!(
        call!(rm_hepspectral_langaus_pdf_ratio, b, core::ptr::null_mut()),
        0
    );
    let c = LangausPdfI64 {
        x: 2,
        parameters: LANGAUS,
        result: &raw mut whole,
    };
    assert_eq!(
        call!(rm_hepspectral_langaus_pdf_i64, c, core::ptr::null_mut()),
        0
    );
    assert_eq!(plain, ratio);
    assert_eq!(plain, whole);
    let (mut cdf, mut cdf_ratio, mut cdf_whole) = (0.0, 0.0, 0.0);
    let a = LangausCdf64 {
        x: 1.0,
        parameters: LANGAUS,
        result: &raw mut cdf,
    };
    assert_eq!(
        call!(rm_hepspectral_langaus_cdf, a, core::ptr::null_mut()),
        0
    );
    let b = LangausCdfRatio {
        x: RmRatio { num: 1, den: 1 },
        parameters: LANGAUS,
        result: &raw mut cdf_ratio,
    };
    assert_eq!(
        call!(rm_hepspectral_langaus_cdf_ratio, b, core::ptr::null_mut()),
        0
    );
    let c = LangausCdfI64 {
        x: 1,
        parameters: LANGAUS,
        result: &raw mut cdf_whole,
    };
    assert_eq!(
        call!(rm_hepspectral_langaus_cdf_i64, c, core::ptr::null_mut()),
        0
    );
    assert_eq!(cdf, cdf_ratio);
    assert_eq!(cdf, cdf_whole);
}

#[test]
fn smear_scratch_len_forms_equal_the_plain_function() {
    let (mut plain, mut ratio, mut whole) = (0_usize, 0_usize, 0_usize);
    let a = SmearScratchLen64 {
        n: 4,
        step: 1.0,
        resolution: 0.0,
        result: &raw mut plain,
    };
    assert_eq!(
        call!(rm_hepspectral_smear_scratch_len, a, core::ptr::null_mut()),
        0
    );
    let one = RmRatio { num: 3, den: 3 };
    let b = SmearScratchLenRatio {
        n: 4,
        step: one,
        resolution: RmRatio { num: 0, den: 5 },
        result: &raw mut ratio,
    };
    assert_eq!(
        call!(
            rm_hepspectral_smear_scratch_len_ratio,
            b,
            core::ptr::null_mut()
        ),
        0
    );
    let c = SmearScratchLenI64 {
        n: 4,
        step: 1,
        resolution: 0,
        result: &raw mut whole,
    };
    assert_eq!(
        call!(
            rm_hepspectral_smear_scratch_len_i64,
            c,
            core::ptr::null_mut()
        ),
        0
    );
    assert_eq!(plain, ratio);
    assert_eq!(plain, whole);
}

#[test]
fn two_to_53_plus_1_and_zero_denominator_are_errors() {
    let mut out = 0_usize;
    let mut info = detail();
    let big = SmearScratchLenI64 {
        n: 4,
        step: 9_007_199_254_740_993,
        resolution: 0,
        result: &raw mut out,
    };
    assert_eq!(
        call!(rm_hepspectral_smear_scratch_len_i64, big, &raw mut info),
        1
    );
    assert_eq!(&info.name[..info.name_len], b"step");
    let exact = SmearScratchLenI64 {
        n: 4,
        step: 9_007_199_254_740_992,
        resolution: 0,
        result: &raw mut out,
    };
    assert_eq!(
        call!(rm_hepspectral_smear_scratch_len_i64, exact, &raw mut info),
        0
    );
    let zero = SmearScratchLenRatio {
        n: 4,
        step: RmRatio { num: 1, den: 0 },
        resolution: RmRatio { num: 0, den: 1 },
        result: &raw mut out,
    };
    assert_eq!(
        call!(rm_hepspectral_smear_scratch_len_ratio, zero, &raw mut info),
        1
    );
    let wide = LangausPdfRatio {
        x: RmRatio {
            num: i64::MAX,
            den: 1,
        },
        parameters: LANGAUS,
        result: core::ptr::null_mut(),
    };
    assert_eq!(
        call!(rm_hepspectral_langaus_pdf_ratio, wide, &raw mut info),
        4
    );
}

#[test]
fn a_value_above_the_range_of_f32_is_an_error() {
    let mut out = 0.0_f32;
    let mut info = detail();
    let args = LangausPdf32 {
        x: f32::INFINITY,
        parameters: Langaus32 {
            location: 0.0,
            width: 1.0,
            sigma: 0.5,
        },
        result: &raw mut out,
    };
    assert_ne!(
        call!(rm_hepspectral_langaus_pdf_f32, args, &raw mut info),
        0
    );
}

#[test]
fn each_form_of_the_list_has_an_export_or_a_reason() {
    let list = include_str!("../../docs/number-forms.tsv");
    let header = include_str!("../include/ricemath_hep_spectral.h");
    let page = include_str!("../../docs/c-api.md");
    for line in list.lines().skip(1) {
        let cell: Vec<&str> = line.split('\t').collect();
        let function = cell[1];
        for (column, suffix) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            if cell[column] == "-" {
                continue;
            }
            let name = format!("int32_t rm_hepspectral_{function}{suffix}(");
            assert!(
                header.contains(&name) || page.contains(&format!("`{function}`: no `{suffix}`")),
                "{function}{suffix} has no export and no reason on the page"
            );
        }
    }
}
