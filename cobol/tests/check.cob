*> Tests of the COBOL binding. They replay tests/fixtures/values.tsv, call each function of the
*> header (also the _u and _f32 forms) and send rejected input to the C library.
*> HEP_SPECTRAL_FIXTURES names the fixture file; the default is tests/fixtures/values.tsv.
identification division.
program-id. check.
environment division.
input-output section.
file-control.
    select fix assign to dynamic fname organization line sequential file status fs.
data division.
file section.
fd fix.
01 fix-rec pic x(12000).
working-storage section.
copy HSDETAIL.
copy HSSTATUS.
copy HSTYPES.
copy HSTYPES32.
01 fname pic x(1024).
01 fs pic xx.
01 eof-flag pic 9 value 0.
01 checks binary-long value 0.
01 failures binary-long value 0.
01 rows binary-long value 0.
01 ok-flag pic 9.
01 what pic x(70).
01 st binary-long.
01 i binary-long.
01 tab pic x value x"09".
01 hdr.
   05 filler pic x(8) value "function".
   05 filler pic x value x"09".
01 passed pic z(5)9.
01 f-name pic x(64).
01 f-args pic x(12000).
01 f-err pic x(64).
01 f-val pic x(6000).
01 f-scale pic x(6000).
01 a1 pic x(6000).
01 a2 pic x(6000).
01 a3 pic x(6000).
01 a4 pic x(6000).
01 a5 pic x(6000).
01 a6 pic x(6000).
01 t1. 05 e1 comp-2 occurs 2000.
01 t2. 05 e2 comp-2 occurs 2000.
01 t3. 05 e3 comp-2 occurs 2000.
01 t4. 05 e4 comp-2 occurs 2000.
01 t5. 05 e5 comp-2 occurs 2000.
01 t6. 05 e6 comp-2 occurs 2000.
01 w. 05 ew comp-2 occurs 2000.
01 o1. 05 eo1 comp-2 occurs 2000.
01 o2. 05 eo2 comp-2 occurs 2000.
01 o3. 05 eo3 comp-2 occurs 2000.
01 n1 binary-double unsigned.
01 n2 binary-double unsigned.
01 n3 binary-double unsigned.
01 n4 binary-double unsigned.
01 n5 binary-double unsigned.
01 n6 binary-double unsigned.
01 nw binary-double unsigned.
01 nn binary-double unsigned.
01 nvec binary-double unsigned.
01 moments binary-double unsigned.
01 rows-n binary-double unsigned.
01 cols-n binary-double unsigned.
01 krows-n binary-double unsigned.
01 kcols-n binary-double unsigned.
01 sl binary-double unsigned.
01 ring-n binary-double unsigned.
01 efname pic x(1024).
01 efs pic xx.
01 tol comp-2.
01 scale comp-2.
01 diff comp-2.
01 step-v comp-2.
01 res-v comp-2.
01 x-v comp-2.
01 r1 comp-2.
01 r2 comp-2.
01 r3 comp-2.
01 pi-v comp-2.
01 law pic x(16).
01 cb usage procedure-pointer.
01 pair-a.
   05 pa-first comp-2.
   05 pa-second comp-2.
01 pair-b.
   05 pb-first comp-2.
   05 pb-second comp-2.
01 pair-c.
   05 pc-first comp-2.
   05 pc-second comp-2.
01 f1. 05 ef1 comp-1 occurs 16.
01 f2. 05 ef2 comp-1 occurs 16.
01 fo1. 05 efo1 comp-1 occurs 16.
01 fx comp-1.
01 fstep comp-1.
01 fres comp-1.
01 fr comp-1.
01 fpair.
   05 fpair-first comp-1.
   05 fpair-second comp-1.
procedure division.
main.
    move 3.141592653589793 to pi-v
    perform test-fixtures
    perform test-functions
    perform test-float-functions
    perform test-event-shapes
    perform test-errors
    compute passed = checks - failures
    display "hepspectral cobol: " function trim(passed) " of " checks " checks passed"
    if failures not = 0
        move 1 to return-code
    end-if
    stop run.

do-check.
    add 1 to checks
    if ok-flag = 0
        add 1 to failures
        display "FAILED: " function trim(what)
    end-if.

*> ok-flag is 1 when status st is zero.
check-status.
    move 0 to ok-flag
    if st = HS-OK
        move 1 to ok-flag
    end-if
    perform do-check.

*> ok-flag is 1 when o1(1..nw) agrees with w(1..nw) at tol.
compare-got.
    move 1 to ok-flag
    perform varying i from 1 by 1 until i > nw
        compute diff = function abs(eo1(i) - ew(i))
        if diff <= tol
            continue
        else
            move 0 to ok-flag
        end-if
    end-perform
    perform do-check.

parse-args.
    move spaces to a1 a2 a3 a4 a5 a6
    unstring f-args delimited by ";" into a1 a2 a3 a4 a5 a6
    end-unstring.

test-fixtures.
    accept fname from environment "HEP_SPECTRAL_FIXTURES"
    if fname = spaces
        move "tests/fixtures/values.tsv" to fname
    end-if
    open input fix
    move "the fixture file opens" to what
    if fs = "00"
        move 1 to ok-flag
    else
        move 0 to ok-flag
    end-if
    perform do-check
    if fs not = "00"
        exit paragraph
    end-if
    perform until eof-flag = 1
        read fix at end
            move 1 to eof-flag
        not at end
            if fix-rec(1:1) not = "#" and fix-rec(1:9) not = hdr
                perform handle-row
            end-if
        end-read
    end-perform
    close fix
    move "many fixture rows were replayed" to what
    if rows > 50
        move 1 to ok-flag
    else
        move 0 to ok-flag
    end-if
    perform do-check.

handle-row.
    move spaces to f-name f-args f-err f-val f-scale
    unstring fix-rec delimited by tab into f-name f-args f-err f-val f-scale
    end-unstring
    *> A row with an error kind has no value; the rejection tests cover the errors.
    if f-err not = spaces
        exit paragraph
    end-if
    add 1 to rows
    perform parse-args
    call "listparse" using f-val t6 nw
    move t6 to w
    call "listparse" using f-scale t6 n6
    move e6(1) to scale
    compute tol = 512 * 2.220446049250313E-16 * scale
    move spaces to what
    string "fixture " function trim(f-name) delimited by size into what
    evaluate function trim(f-name)
        when "fox_wolfram" perform row-fox-wolfram
        when "smear" perform row-smear
        when "langaus" perform row-langaus
        when "compound_poisson" perform row-compound-poisson
        when "wiener_deconvolve" perform row-wiener
        when "jet_image_filter" perform row-jet
        when "optimal_filter" perform row-optimal
        when "beam_tune" perform row-beam-tune
        when "transverse_momentum" perform row-transverse
        when "characteristic_inversion" perform row-inversion
        when other
            move 0 to ok-flag
            move "unhandled fixture row" to what
            perform do-check
    end-evaluate.

row-fox-wolfram.
    call "listparse" using a1 t1 n1
    compute nvec = n1 / 3
    move nw to moments
    call "hs_fox_wolfram" using by reference t1 by value nvec moments by reference o1 hs-detail returning st
    perform check-status
    if st = HS-OK
        perform compare-got
    end-if.

row-smear.
    call "listparse" using a1 t1 n1
    call "listparse" using a2 t2 n2
    call "listparse" using a3 t3 n3
    move e1(1) to step-v
    move e2(1) to res-v
    call "hs_smear" using by reference t3 by value n3 step-v res-v by reference o1 hs-detail returning st
    perform check-status
    if st = HS-OK
        perform compare-got
    end-if.

row-langaus.
    call "listparse" using a1 t1 n1
    call "listparse" using a2 t2 n2
    move e1(1) to x-v
    move 0 to hs-langaus-location
    move 1 to hs-langaus-width
    move e2(1) to hs-langaus-sigma
    call "hs_langaus_pdf" using by value x-v by reference hs-langaus r1 hs-detail returning st
    perform check-status
    call "hs_langaus_cdf" using by value x-v by reference hs-langaus r2 hs-detail returning st
    perform check-status
    move r1 to eo1(1)
    move r2 to eo1(2)
    perform compare-got.

row-compound-poisson.
    call "listparse" using a1 t1 n1
    call "listparse" using a2 t2 n2
    move e1(1) to x-v
    move nw to nn
    call "hs_compound_poisson" using by value x-v by reference t2 by value n2 nn by reference o1 hs-detail
        returning st
    perform check-status
    if st = HS-OK
        perform compare-got
    end-if
    call "hs_compound_poisson_panjer" using by value x-v by reference t2 by value n2 nn by reference o1 hs-detail
        returning st
    perform check-status
    if st = HS-OK
        move "compound_poisson_panjer" to what
        perform compare-got
    end-if.

row-wiener.
    call "listparse" using a1 t1 n1
    call "listparse" using a2 t2 n2
    call "listparse" using a3 t3 n3
    call "listparse" using a4 t4 n4
    call "hs_wiener_deconvolve" using by reference t1 by value n1 by reference t2 by value n2
        by reference t3 by value n3 by reference t4 by value n4 by reference o1 hs-detail returning st
    perform check-status
    if st = HS-OK
        perform compare-got
    end-if.

row-jet.
    call "listparse" using a1 t1 n1
    call "listparse" using a2 t2 n2
    call "listparse" using a3 t3 n3
    call "listparse" using a4 t4 n4
    call "listparse" using a5 t5 n5
    call "listparse" using a6 t6 n6
    compute rows-n = e1(1)
    compute cols-n = e2(1)
    compute krows-n = e4(1)
    compute kcols-n = e5(1)
    call "hs_jet_image_filter" using by reference t3 by value rows-n cols-n by reference t6
        by value krows-n kcols-n by reference o1 hs-detail returning st
    perform check-status
    if st = HS-OK
        perform compare-got
    end-if.

row-optimal.
    call "listparse" using a1 t1 n1
    call "listparse" using a2 t2 n2
    call "listparse" using a3 t3 n3
    call "hs_optimal_filter" using by reference t1 by value n1 by reference t2 by value n2
        by reference t3 by value n3 by reference o1 o2 pair-a hs-detail returning st
    perform check-status
    if st = HS-OK
        perform varying i from 1 by 1 until i > n1
            move eo2(i) to eo1(n1 + i)
        end-perform
        move "optimal_filter variances are positive" to what
        move 0 to ok-flag
        if pa-first > 0 and pa-second > 0
            move 1 to ok-flag
        end-if
        perform do-check
        move "optimal_filter" to what
        perform compare-got
    end-if.

row-beam-tune.
    call "listparse" using a1 t1 n1
    call "listparse" using a2 t2 n2
    move e1(1) to r1
    perform varying i from 1 by 1 until i > r1
        compute eo2(i) = function cos(2 * pi-v * (ew(1) * (i - 1) + e2(1)))
    end-perform
    move r1 to nn
    compute tol = 1.0E-6 * scale
    call "hs_beam_tune" using by reference o2 by value nn by reference r2 hs-detail returning st
    perform check-status
    move r2 to eo1(1)
    perform compare-got.

row-transverse.
    call "listparse" using a2 t2 n2
    move e2(1) to x-v
    move 0.001 to step-v
    move 4096 to nn
    if function trim(a1) = "gauss"
        set cb to entry "int-gauss"
    else
        set cb to entry "int-power"
    end-if
    call "hs_transverse_momentum" using by value cb x-v step-v nn by reference hs-inverted hs-detail
        returning st
    perform check-status
    move hs-inverted-value to eo1(1)
    compute tol = 1.0E-10 * scale
    perform compare-got.

row-inversion.
    call "listparse" using a2 t2 n2
    move e2(1) to x-v
    move function trim(a1) to law
    evaluate law
        when "normal" set cb to entry "phi-normal"
        when "cauchy" set cb to entry "phi-cauchy"
        when "laplace" set cb to entry "phi-laplace"
        when other set cb to entry "phi-gamma3"
    end-evaluate
    if law = "normal" or law = "cauchy"
        move 1.0E-10 to hs-limits-tolerance
    else
        move 1.0E-7 to hs-limits-tolerance
    end-if
    move 1.0E8 to hs-limits-t-max
    move 200000 to hs-limits-max-panels
    call "hs_density_at" using by value cb x-v by reference hs-limits hs-inverted hs-detail returning st
    perform check-status
    move hs-inverted-value to eo1(1)
    call "hs_distribution_at" using by value cb x-v by reference hs-limits hs-inverted hs-detail
        returning st
    perform check-status
    move hs-inverted-value to eo1(2)
    compute tol = hs-limits-tolerance * scale
    perform compare-got.

load-x4.
    move 1 to e1(1)
    move 2 to e1(2)
    move 3 to e1(3)
    move 2 to e1(4)
    move 0.25 to e2(1)
    move 0.5 to e2(2)
    move 0.25 to e2(3)
    perform varying i from 1 by 1 until i > 6
        move 0.1 to e3(i)
    end-perform
    move 1 to e4(1)
    move 0 to e4(2)
    move 0 to e4(3)
    move 0 to e4(4)
    perform varying i from 1 by 1 until i > 4
        move 1 to e5(i)
    end-perform
    move 4 to n1
    move 1 to step-v
    move 0.5 to res-v.

*> out equals out-u (value part has the same bits) and out-sd is not negative: ok-flag.
same-and-nonnegative.
    move 1 to ok-flag
    perform varying i from 1 by 1 until i > nn
        if eo1(i) not = eo2(i) or eo3(i) < 0
            move 0 to ok-flag
        end-if
    end-perform
    perform do-check.

test-functions.
    perform load-x4
    move 4 to nn
    move 3 to n2
    move 4 to n3
    call "hs_smear_scratch_len" using by value n1 step-v res-v by reference sl hs-detail returning st
    move "smear_scratch_len" to what
    perform check-status
    call "hs_smear_kernel_scratch_len" using by value n1 n2 by reference sl hs-detail returning st
    move "smear_kernel_scratch_len" to what
    perform check-status
    call "hs_compound_poisson_scratch_len" using by value n1 n2 by reference sl hs-detail returning st
    move "compound_poisson_scratch_len" to what
    perform check-status

    call "hs_smear" using by reference t1 by value n1 step-v res-v by reference o1 hs-detail returning st
    call "hs_smear_u" using by reference t1 by value n1 by reference t3 by value n3 step-v res-v
        by reference o2 o3 hs-detail returning st
    move "smear_u has the same value as smear" to what
    perform same-and-nonnegative

    call "hs_smear_kernel" using by reference t1 by value n1 by reference t2 by value n2 by reference o1
        hs-detail returning st
    call "hs_smear_kernel_u" using by reference t1 by value n1 by reference t3 by value n3 by reference t2
        by value n2 by reference o2 o3 hs-detail returning st
    move "smear_kernel_u has the same value as smear_kernel" to what
    perform same-and-nonnegative

    call "hs_wiener_deconvolve" using by reference t1 by value n1 by reference t4 by value n1
        by reference t3 by value n3 by reference t5 by value n1 by reference o1 hs-detail returning st
    call "hs_wiener_deconvolve_u" using by reference t1 by value n1 by reference t4 by value n1
        by reference t3 by value n3 by reference t5 by value n1 by reference t6 by value n3
        by reference o2 o3 hs-detail returning st
    move "wiener_deconvolve_u has the same value as wiener_deconvolve" to what
    perform same-and-nonnegative

    move 2 to rows-n
    move 2 to cols-n
    move 1 to krows-n
    move 1 to kcols-n
    call "hs_jet_image_filter" using by reference t1 by value rows-n cols-n by reference t5
        by value krows-n kcols-n by reference o1 hs-detail returning st
    call "hs_jet_image_filter_u" using by reference t1 by value rows-n cols-n by reference t3 by value n3
        by reference t5 by value krows-n kcols-n by reference o2 o3 hs-detail returning st
    move "jet_image_filter_u has the same value as jet_image_filter" to what
    perform same-and-nonnegative
    move "jet_image_filter with a one pixel kernel keeps the image" to what
    move 1 to ok-flag
    perform varying i from 1 by 1 until i > 4
        if eo1(i) not = e1(i)
            move 0 to ok-flag
        end-if
    end-perform
    perform do-check

    move 1 to e6(1)
    move 0 to e6(2)
    move 0 to e6(3)
    move 0 to e6(4)
    move 1 to e6(5)
    move 0 to e6(6)
    move 2 to nvec
    move 7 to moments
    move 7 to nn
    call "hs_fox_wolfram" using by reference t6 by value nvec moments by reference o1 hs-detail returning st
    move 0.1 to e2(1) e2(2) e2(3) e2(4) e2(5) e2(6)
    call "hs_fox_wolfram_u" using by reference t6 by value nvec by reference t2 by value nvec moments
        by reference o2 o3 hs-detail returning st
    move "fox_wolfram_u has the same value as fox_wolfram" to what
    perform same-and-nonnegative

    move 0.5 to x-v
    move 6 to nn
    move 3 to n2
    move 0 to e1(1)
    move 0.5 to e1(2)
    move 0.5 to e1(3)
    move 0.01 to e2(1) e2(2) e2(3)
    move 0.5 to r1
    move 0.1 to r2
    call "hs_compound_poisson" using by value r1 by reference t1 by value n2 nn by reference o1 hs-detail
        returning st
    call "hs_compound_poisson_u" using by value r1 by reference t1 by value n2 r2 by reference t2
        by value n2 nn by reference o2 o3 hs-detail returning st
    move "compound_poisson_u has the same value as compound_poisson" to what
    perform same-and-nonnegative

    perform varying i from 1 by 1 until i > 32
        evaluate function mod(i - 1, 4)
            when 0 move 1 to eo1(i)
            when 2 move -1 to eo1(i)
            when other move 0 to eo1(i)
        end-evaluate
    end-perform
    move 32 to nn
    move 1 to n2
    move 0.01 to e2(1)
    call "hs_beam_tune" using by reference o1 by value nn by reference r1 hs-detail returning st
    call "hs_beam_tune_u" using by reference o1 by value nn by reference t2 by value n2 by reference pair-a
        hs-detail returning st
    move "beam_tune_u has the same value as beam_tune" to what
    move 0
        to ok-flag
    if r1 = pa-first and pa-second >= 0
        move 1 to ok-flag
    end-if
    perform do-check
    move "beam_tune of a period four signal" to what
    move 0 to ok-flag
    if function abs(r1 - 0.25) < 1.0E-3
        move 1 to ok-flag
    end-if
    perform do-check

    move 0 to hs-langaus-location
    move 1 to hs-langaus-width
    move 0.5 to hs-langaus-sigma
    move 0.01 to hs-langaus-std-location hs-langaus-std-width hs-langaus-std-sigma
    call "hs_langaus_pdf" using by value x-v by reference hs-langaus r1 hs-detail returning st
    call "hs_langaus_pdf_u" using by value x-v by reference hs-langaus hs-langaus-std pair-a hs-detail
        returning st
    move "langaus_pdf_u has the same value as langaus_pdf" to what
    move 0 to ok-flag
    if r1 = pa-first and pa-second >= 0
        move 1 to ok-flag
    end-if
    perform do-check
    call "hs_langaus_cdf" using by value x-v by reference hs-langaus r2 hs-detail returning st
    call "hs_langaus_cdf_u" using by value x-v by reference hs-langaus hs-langaus-std pair-a hs-detail
        returning st
    move "langaus_cdf_u has the same value as langaus_cdf" to what
    move 0 to ok-flag
    if r2 = pa-first and pa-second >= 0 and r2 > 0 and r2 < 1
        move 1 to ok-flag
    end-if
    perform do-check
    call "hs_langaus_mode" using by reference hs-langaus r3 hs-detail returning st
    move "langaus_mode status" to what
    perform check-status
    move r3 to x-v
    call "hs_langaus_pdf" using by value x-v by reference hs-langaus r1 hs-detail returning st
    compute x-v = r3 + 0.1
    call "hs_langaus_pdf" using by value x-v by reference hs-langaus r2 hs-detail returning st
    compute x-v = r3 - 0.1
    call "hs_langaus_pdf" using by value x-v by reference hs-langaus pa-first hs-detail returning st
    move "langaus_mode is a maximum" to what
    move 0 to ok-flag
    if r1 >= r2 and r1 >= pa-first
        move 1 to ok-flag
    end-if
    perform do-check

    perform test-filter
    perform test-callbacks.

test-filter.
    move 0.3333333333333333 to e1(1)
    move 0.4444444444444444 to e1(2)
    move 0.3333333333333333 to e1(3)
    move 0 to e2(1)
    move 0.5 to e2(2)
    move 0.3125 to e2(3)
    move 1 to e3(1) e3(5) e3(9)
    move 0.3 to e3(2) e3(4) e3(6) e3(8)
    move 0.1 to e3(3) e3(7)
    move 3 to nn
    move 9 to n3
    call "hs_optimal_filter" using by reference t1 by value nn by reference t2 by value nn
        by reference t3 by value n3 by reference o1 o2 pair-a hs-detail returning st
    move "optimal_filter" to what
    perform check-status
    move 0.1 to e4(1)
    move 1 to n4
    move 1 to e5(1)
    move 2 to e5(2)
    move 3 to e5(3)
    call "hs_apply_filter" using by reference t5 by value nn by reference o1 by value nn by reference o2
        by value nn by reference pair-b hs-detail returning st
    call "hs_apply_filter_u" using by reference t5 by value nn by reference o1 by value nn by reference o2
        by value nn by reference t4 by value n4 by reference hs-quad hs-detail returning st
    move "apply_filter_u has the same value as apply_filter" to what
    move 0 to ok-flag
    if pb-first = hs-quad-value-first and pb-second = hs-quad-value-second
       and hs-quad-std-first >= 0 and hs-quad-std-second >= 0
        move 1 to ok-flag
    end-if
    perform do-check.

test-callbacks.
    move 0 to x-v
    move 1.0E-8 to hs-limits-tolerance
    move 1.0E8 to hs-limits-t-max
    move 200000 to hs-limits-max-panels
    set cb to entry "phi-normal"
    call "hs_density_at" using by value cb x-v by reference hs-limits hs-inverted hs-detail returning st
    move "density_at calls a COBOL program" to what
    perform check-status
    move 0 to ok-flag
    if function abs(hs-inverted-value - 0.3989422804014327) < 1.0E-7
        move 1 to ok-flag
    end-if
    perform do-check
    call "hs_distribution_at" using by value cb x-v by reference hs-limits hs-inverted hs-detail
        returning st
    move "distribution_at calls a COBOL program" to what
    perform check-status
    move 0 to ok-flag
    if function abs(hs-inverted-value - 0.5) < 1.0E-7
        move 1 to ok-flag
    end-if
    perform do-check.

test-float-functions.
    *> The float forms use COMP-1 arrays and scalars. Their results agree with double at float precision.
    move 0 to hs32-langaus-location
    move 1 to hs32-langaus-width
    move 0.5 to hs32-langaus-sigma
    move 0.5 to fx
    call "hs_langaus_pdf_f32" using by value fx by reference hs32-langaus fr hs-detail returning st
    move "langaus_pdf_f32" to what
    perform check-status
    move 0 to hs-langaus-location
    move 1 to hs-langaus-width
    move 0.5 to hs-langaus-sigma
    move 0.5 to x-v
    call "hs_langaus_pdf" using by value x-v by reference hs-langaus r1 hs-detail returning st
    move "langaus_pdf_f32 agrees with langaus_pdf" to what
    move 0 to ok-flag
    if function abs(fr - r1) < 1.0E-4
        move 1 to ok-flag
    end-if
    perform do-check
    move 1 to ef1(1)
    move 2 to ef1(2)
    move 3 to ef1(3)
    move 2 to ef1(4)
    move 1 to fstep
    move 0.5 to fres
    move 4 to nn
    call "hs_smear_f32" using by reference f1 by value nn fstep fres by reference fo1 hs-detail returning st
    move "smear_f32" to what
    perform check-status
    move 1 to ef2(1)
    move 0 to ef2(2)
    move 0 to ef2(3)
    move 0 to ef2(4)
    move 1 to ef2(5)
    move 0 to ef2(6)
    move 2 to nvec
    move 7 to moments
    call "hs_fox_wolfram_f32" using by reference f2 by value nvec moments by reference fo1 hs-detail
        returning st
    move "fox_wolfram_f32" to what
    perform check-status
    move 0 to ef2(1)
    call "hs_beam_tune_f32" using by reference f2 by value nvec by reference fr hs-detail returning st
    move "beam_tune_f32 gives a status" to what
    move 0 to ok-flag
    if st >= 0 and st <= 5
        move 1 to ok-flag
    end-if
    perform do-check
    move 0.001 to fstep
    move 4096 to nn
    move 1 to fx
    set cb to entry "int-gauss-f32"
    call "hs_transverse_momentum_f32" using by value cb fx fstep nn by reference hs32-inverted hs-detail
        returning st
    move "transverse_momentum_f32" to what
    perform check-status.

*> ok-flag is 1 when o3(1..nw) agrees with w(1..nw) at tol.
compare-o3.
    move 1 to ok-flag
    perform varying i from 1 by 1 until i > nw
        compute diff = function abs(eo3(i) - ew(i))
        if diff <= tol
            continue
        else
            move 0 to ok-flag
        end-if
    end-perform
    perform do-check.

*> Given the event shape fixtures, each function agrees within 1024 epsilons; the uncertainty
*> forms keep the value; rejected input gives a status.
test-event-shapes.
    accept fname from environment "HEP_SPECTRAL_EVENT_FIXTURES"
    if fname = spaces
        move "tests/fixtures/event_shapes.tsv" to fname
    end-if
    move 0 to eof-flag
    move 0 to rows
    open input fix
    move "the event shape fixture file opens" to what
    if fs = "00"
        move 1 to ok-flag
    else
        move 0 to ok-flag
    end-if
    perform do-check
    if fs not = "00"
        exit paragraph
    end-if
    perform until eof-flag = 1
        read fix at end
            move 1 to eof-flag
        not at end
            if fix-rec(1:1) not = "#" and fix-rec(1:9) not = hdr
                perform event-row
            end-if
        end-read
    end-perform
    close fix
    move "event shape fixture rows were replayed" to what
    if rows > 10
        move 1 to ok-flag
    else
        move 0 to ok-flag
    end-if
    perform do-check
    perform event-extra.

event-row.
    move spaces to f-name f-args f-err f-val f-scale
    unstring fix-rec delimited by tab into f-name f-args f-err f-val f-scale
    end-unstring
    add 1 to rows
    perform parse-args
    call "listparse" using f-val t6 nw
    move t6 to w
    call "listparse" using f-scale t6 n6
    compute tol = 1024 * 2.220446049250313E-16 * e6(1)
    call "listparse" using a1 t1 n1
    compute nvec = n1 / 3
    move spaces to what
    string "event shape fixture " function trim(f-name) delimited by size into what
    evaluate function trim(f-name)
        when "thrust"
            call "hs_thrust" using by reference t1 by value nvec by reference o1 hs-detail returning st
            move eo1(1) to eo3(1)
            move eo1(5) to eo3(2)
            move eo1(9) to eo3(3)
        when "tensors"
            call "hs_sphericity" using by reference t1 by value nvec by reference o1 hs-detail returning st
            call "hs_linear_tensor" using by reference t1 by value nvec by reference o2 hs-detail returning st
            move eo1(1) to eo3(1)
            move eo1(2) to eo3(2)
            move eo2(1) to eo3(3)
            move eo2(2) to eo3(4)
            move eo1(3) to eo3(5)
            move eo1(4) to eo3(6)
            move eo1(5) to eo3(7)
            move eo2(3) to eo3(8)
            move eo2(4) to eo3(9)
            move eo2(5) to eo3(10)
        when "event_isotropy"
            call "listparse" using a2 t2 n2
            compute ring-n = e2(1)
            call "hs_event_isotropy" using by reference t1 by value nvec ring-n by reference o3 hs-detail
                returning st
        when other
            move 8 to st
    end-evaluate
    if f-err not = spaces
        move 0 to ok-flag
        if st = HS-INVALID move 1 to ok-flag end-if
        perform do-check
        exit paragraph
    end-if
    perform check-status
    if st = HS-OK
        perform compare-o3
    end-if.

event-extra.
    move 1 to e1(1)
    move 2 to e1(2)
    move 3 to e1(3)
    move -1 to e1(4)
    move 0.5 to e1(5)
    move 2 to e1(6)
    move 0.2 to e1(7)
    move -1 to e1(8)
    move 1 to e1(9)
    move 0.01 to e2(1) e2(2) e2(3) e2(4) e2(5) e2(6) e2(7) e2(8) e2(9)
    move 3 to nvec
    call "hs_thrust" using by reference t1 by value nvec by reference o1 hs-detail returning st
    call "hs_thrust_u" using by reference t1 by value nvec by reference t2 by value nvec by reference o2 o3
        hs-detail returning st
    move "thrust_u has the same value as thrust" to what
    move 12 to nn
    perform same-and-nonnegative
    call "hs_sphericity" using by reference t1 by value nvec by reference o1 hs-detail returning st
    call "hs_sphericity_u" using by reference t1 by value nvec by reference t2 by value nvec by reference o2 o3
        hs-detail returning st
    move "sphericity_u has the same value as sphericity" to what
    move 5 to nn
    perform same-and-nonnegative
    call "hs_linear_tensor" using by reference t1 by value nvec by reference o1 hs-detail returning st
    call "hs_linear_tensor_u" using by reference t1 by value nvec by reference t2 by value nvec by reference o2 o3
        hs-detail returning st
    move "linear_tensor_u has the same value as linear_tensor" to what
    move 5 to nn
    perform same-and-nonnegative
    call "hs_event_isotropy_work_len" using by value nvec by reference sl hs-detail returning st
    move "event_isotropy_work_len" to what
    perform check-status
    move "event_isotropy_work_len is two for each particle" to what
    move 0 to ok-flag
    if sl = 6
        move 1 to ok-flag
    end-if
    perform do-check
    move 0 to ring-n
    call "hs_event_isotropy" using by reference t1 by value nvec ring-n by reference o3 hs-detail returning st
    move "event_isotropy with 0 ring points is rejected" to what
    move 0 to ok-flag
    if st = HS-INVALID
        move 1 to ok-flag
    end-if
    perform do-check
    move 0 to nvec
    call "hs_thrust" using by reference t1 by value nvec by reference o1 hs-detail returning st
    move "thrust of no momenta is rejected" to what
    move 0 to ok-flag
    if st not = HS-OK
        move 1 to ok-flag
    end-if
    perform do-check.

test-errors.
    perform load-x4
    move 0 to step-v
    move 1 to res-v
    call "hs_smear" using by reference t1 by value n1 step-v res-v by reference o1 hs-detail returning st
    move "smear step 0 is rejected with a status" to what
    move 0 to ok-flag
    if st = HS-INVALID and hs-name(1:4) = "step" and hs-reason-len > 0
        move 1 to ok-flag
    end-if
    perform do-check
    move 1 to step-v
    move 0 to res-v
    move 1 to n2
    call "hs_smear" using by reference t1 by value n2 step-v res-v by reference o1 hs-detail returning st
    move "the process goes on after an error" to what
    perform check-status
    move 0.5 to res-v
    move -1 to e3(1)
    move 1 to n2
    call "hs_smear_u" using by reference t1 by value n1 by reference t3 by value n2 step-v res-v
        by reference o2 o3 hs-detail returning st
    move "a negative std_dev is rejected" to what
    move 0 to ok-flag
    if st not = HS-OK
        move 1 to ok-flag
    end-if
    perform do-check
    move 1 to n2
    call "hs_beam_tune" using by reference t1 by value n2 by reference r1 hs-detail returning st
    move "beam_tune with one sample is rejected" to what
    move 0 to ok-flag
    if st not = HS-OK and hs-name-len > 0
        move 1 to ok-flag
    end-if
    perform do-check
    move 2 to krows-n
    move 2 to kcols-n
    move 2 to rows-n
    move 2 to cols-n
    call "hs_jet_image_filter" using by reference t1 by value rows-n cols-n by reference t2
        by value krows-n kcols-n by reference o1 hs-detail returning st
    move "jet_image_filter with an even kernel is rejected" to what
    move 0 to ok-flag
    if st not = HS-OK
        move 1 to ok-flag
    end-if
    perform do-check
    set cb to entry "int-gauss"
    move 0 to x-v
    move 0.001 to step-v
    move 16 to nn
    call "hs_transverse_momentum" using by value cb x-v step-v nn by reference hs-inverted hs-detail
        returning st
    move "transverse_momentum with q 0 is rejected" to what
    move 0 to ok-flag
    if st not = HS-OK
        move 1 to ok-flag
    end-if
    perform do-check
    set cb to null
    move 0 to x-v
    call "hs_density_at" using by value cb x-v by reference hs-limits hs-inverted hs-detail returning st
    move "density_at with a null callback gives status 4" to what
    move 0 to ok-flag
    if st = HS-NULL
        move 1 to ok-flag
    end-if
    perform do-check
    perform load-x4
    move 4 to n1
    call "hs_smear" using by reference t1 by value n1 step-v res-v by reference o1 hs-detail returning st
    move 1 to step-v
    move 0.5 to res-v
    call "hs_smear" using by reference t1 by value n1 step-v res-v by reference o1 hs-detail returning st
    move "the library works after the errors" to what
    perform check-status.
end program check.
