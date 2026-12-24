*> Callbacks and helpers of the tests. Each callback is a COBOL program that the C library calls
*> through a PROCEDURE-POINTER (SET pointer TO ENTRY "name"). A phi callback gets the
*> coordinate t and gives the real and imaginary part. An integrand callback gets b and gives its value.
identification division.
program-id. phi-normal.
data division.
linkage section.
01 t comp-2.
01 re comp-2.
01 im comp-2.
procedure division using by reference t re im.
    compute re = function exp(0 - t * t / 2)
    move 0 to im
    goback.
end program phi-normal.

identification division.
program-id. phi-cauchy.
data division.
linkage section.
01 t comp-2.
01 re comp-2.
01 im comp-2.
procedure division using by reference t re im.
    compute re = function exp(0 - function abs(t))
    move 0 to im
    goback.
end program phi-cauchy.

identification division.
program-id. phi-laplace.
data division.
linkage section.
01 t comp-2.
01 re comp-2.
01 im comp-2.
procedure division using by reference t re im.
    compute re = 1 / (1 + t * t)
    move 0 to im
    goback.
end program phi-laplace.

identification division.
program-id. phi-gamma3.
data division.
working-storage section.
01 d comp-2.
linkage section.
01 t comp-2.
01 re comp-2.
01 im comp-2.
procedure division using by reference t re im.
    compute d = (1 + t * t) * (1 + t * t) * (1 + t * t)
    compute re = (1 - 3 * t * t) / d
    compute im = (3 * t - t * t * t) / d
    goback.
end program phi-gamma3.

identification division.
program-id. phi-one.
data division.
linkage section.
01 t comp-2.
01 re comp-2.
01 im comp-2.
procedure division using by reference t re im.
    move 1 to re
    move 0 to im
    goback.
end program phi-one.

identification division.
program-id. int-gauss.
data division.
linkage section.
01 b comp-2.
01 y comp-2.
01 spare comp-2.
procedure division using by reference b y spare.
    compute y = function exp(0 - b * b / 2)
    goback.
end program int-gauss.

identification division.
program-id. int-power.
data division.
linkage section.
01 b comp-2.
01 y comp-2.
01 spare comp-2.
procedure division using by reference b y spare.
    compute y = 1 / ((1 + b * b) * function sqrt(1 + b * b))
    goback.
end program int-power.

*> The float forms: the same callbacks with COMP-1 arguments.
identification division.
program-id. phi-one-f32.
data division.
linkage section.
01 t comp-1.
01 re comp-1.
01 im comp-1.
procedure division using by reference t re im.
    move 1 to re
    move 0 to im
    goback.
end program phi-one-f32.

identification division.
program-id. int-gauss-f32.
data division.
linkage section.
01 b comp-1.
01 y comp-1.
01 spare comp-1.
procedure division using by reference b y spare.
    compute y = function exp(0 - b * b / 2)
    goback.
end program int-gauss-f32.

*> listparse: read the comma separated numbers of text into table. count is the number read, or
*> a number above 2000 (all ones) when the text is wrong.
identification division.
program-id. listparse.
data division.
working-storage section.
01 len binary-double unsigned.
01 maxn binary-double unsigned value 2000.
01 got binary-long.
linkage section.
01 txt pic x(6000).
01 tbl.
   05 elem comp-2 occurs 2000.
01 cnt binary-double unsigned.
procedure division using by reference txt tbl cnt.
    move 6000 to len
    call "hs_parse_list" using by reference txt by value len by reference tbl by value maxn returning got
    if got < 0
        move 99999 to cnt
    else
        move got to cnt
    end if
    goback.
end program listparse.
