! Tests of the Fortran binding. They replay tests/fixtures/values.tsv, call each function of the
! header (also with std_dev) and send rejected input to the C library.
! HEP_SPECTRAL_FIXTURES names the fixture file; the default is ../tests/fixtures/values.tsv.
module check_support
  use, intrinsic :: iso_c_binding, only: c_double
  use hepspectral
  implicit none
  integer, parameter :: dp = c_double
  integer :: failures = 0, checks = 0
  character(len=16) :: law = 'normal'
  logical :: gauss = .true.

  type :: str
    character(len=:), allocatable :: s
  end type str

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    checks = checks + 1
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAILED: ', what
    end if
  end subroutine check

  function close_to(got, want, tol) result(ok)
    real(dp), intent(in) :: got(:), want(:)
    real(dp), intent(in) :: tol
    logical :: ok
    ok = size(got) == size(want)
    if (ok) ok = all(abs(got - want) <= tol)
  end function close_to

  subroutine split(text, sep, parts, np)
    character(len=*), intent(in) :: text
    character, intent(in) :: sep
    type(str), allocatable, intent(out) :: parts(:)
    integer, intent(out) :: np
    integer :: i, start, k
    np = 1
    do i = 1, len(text)
      if (text(i:i) == sep) np = np + 1
    end do
    allocate(parts(np))
    start = 1
    k = 0
    do i = 1, len(text) + 1
      if (i > len(text)) then
        k = k + 1; parts(k)%s = text(start:len(text))
      else if (text(i:i) == sep) then
        k = k + 1; parts(k)%s = text(start:i - 1); start = i + 1
      end if
    end do
  end subroutine split

  function num(text) result(v)
    character(len=*), intent(in) :: text
    real(dp) :: v
    read (text, *) v
  end function num

  function numbers(text) result(v)
    character(len=*), intent(in) :: text
    real(dp), allocatable :: v(:)
    type(str), allocatable :: p(:)
    integer :: np, i
    if (len_trim(text) == 0) then
      allocate(v(0)); return
    end if
    call split(text, ',', p, np)
    allocate(v(np))
    do i = 1, np
      v(i) = num(p(i)%s)
    end do
  end function numbers

  function phi(t) result(r)
    real(dp), intent(in) :: t
    complex(dp) :: r
    select case (trim(law))
    case ('normal')
      r = cmplx(exp(-t * t / 2), 0.0_dp, dp)
    case ('cauchy')
      r = cmplx(exp(-t), 0.0_dp, dp)
    case ('laplace')
      r = cmplx(1 / (1 + t * t), 0.0_dp, dp)
    case default
      r = cmplx((1 - 3 * t * t) / (1 + t * t)**3, (3 * t - t**3) / (1 + t * t)**3, dp)
    end select
  end function phi

  function bfun(b) result(r)
    real(dp), intent(in) :: b
    real(dp) :: r
    if (gauss) then
      r = exp(-b * b / 2)
    else
      r = 1 / ((1 + b * b) * sqrt(1 + b * b))
    end if
  end function bfun

  function one(t) result(r)
    real(dp), intent(in) :: t
    complex(dp) :: r
    r = cmplx(1.0_dp, 0.0_dp, dp) + 0 * t
  end function one

  subroutine replay_row(f)
    type(str), intent(in) :: f(:)
    type(str), allocatable :: a(:)
    integer :: na, n, nrow
    real(dp), allocatable :: want(:), got(:), other(:), mom(:), aw(:), tw(:), turns(:)
    real(dp) :: tol, scale, v, e, v2, e2, vv(2)
    type(hs_error) :: err
    type(hs_limits) :: lim
    character(len=:), allocatable :: name
    integer :: i

    name = f(1)%s
    call split(f(2)%s, ';', a, na)
    want = numbers(f(4)%s)
    scale = num(f(5)%s)
    tol = 512 * epsilon(1.0_dp) * scale
    select case (name)
    case ('fox_wolfram')
      mom = numbers(a(1)%s)
      call hs_fox_wolfram(reshape(mom, [3, size(mom) / 3]), size(want), got, err)
    case ('smear')
      call hs_smear(numbers(a(3)%s), num(a(1)%s), num(a(2)%s), got, err)
    case ('langaus')
      allocate(got(2))
      call hs_langaus_pdf(num(a(1)%s), [0.0_dp, 1.0_dp, num(a(2)%s)], got(1), err)
      call check(err%kind == 0, 'langaus pdf')
      call hs_langaus_cdf(num(a(1)%s), [0.0_dp, 1.0_dp, num(a(2)%s)], got(2), err)
    case ('compound_poisson')
      call hs_compound_poisson(num(a(1)%s), numbers(a(2)%s), size(want), got, err)
      call hs_compound_poisson_panjer(num(a(1)%s), numbers(a(2)%s), size(want), other, err)
      call check(close_to(other, want, tol), 'compound_poisson_panjer ' // a(1)%s)
    case ('wiener_deconvolve')
      call hs_wiener_deconvolve(numbers(a(1)%s), numbers(a(2)%s), numbers(a(3)%s), numbers(a(4)%s), got, err)
    case ('jet_image_filter')
      call hs_jet_image_filter(numbers(a(3)%s), [nint(num(a(1)%s)), nint(num(a(2)%s))], numbers(a(6)%s), &
                               [nint(num(a(4)%s)), nint(num(a(5)%s))], got, err)
    case ('optimal_filter')
      n = size(numbers(a(1)%s))
      call hs_optimal_filter(numbers(a(1)%s), numbers(a(2)%s), numbers(a(3)%s), aw, tw, vv, err)
      call check(all(vv > 0), 'optimal_filter variances')
      got = [aw, tw]
    case ('beam_tune')
      nrow = nint(num(a(1)%s))
      allocate(turns(nrow))
      do i = 1, nrow
        turns(i) = cos(2 * acos(-1.0_dp) * (want(1) * (i - 1) + num(a(2)%s)))
      end do
      allocate(got(1))
      call hs_beam_tune(turns, got(1), err)
      tol = 1.0e-6_dp * scale
    case ('transverse_momentum')
      gauss = a(1)%s == 'gauss'
      allocate(got(1))
      call hs_transverse_momentum(bfun, num(a(2)%s), 0.001_dp, 4096, got(1), e, err)
      tol = 1.0e-10_dp * scale
    case ('characteristic_inversion')
      law = a(1)%s
      if (law == 'normal' .or. law == 'cauchy') then
        tol = 1.0e-10_dp
      else
        tol = 1.0e-7_dp
      end if
      lim = hs_limits(tol, 1.0e8_dp, 200000)
      allocate(got(2))
      call hs_density_at(phi, num(a(2)%s), lim, v, e, err)
      call check(err%kind == 0, 'density_at')
      call hs_distribution_at(phi, num(a(2)%s), lim, v2, e2, err)
      got = [v, v2]
      tol = tol * scale
    case default
      call check(.false., 'unhandled fixture ' // name)
      return
    end select
    call check(err%kind == 0, name // ' status ' // trim(err%name) // ' ' // trim(err%reason))
    if (err%kind == 0) call check(close_to(got, want, tol), name // ' ' // a(1)%s(1:min(40, len(a(1)%s))))
  end subroutine replay_row

  subroutine test_fixtures()
    character(len=:), allocatable :: path
    character(len=200000), save :: line
    character(len=1024) :: env
    integer :: u, ios, np, rows, n
    type(str), allocatable :: f(:)
    call get_environment_variable('HEP_SPECTRAL_FIXTURES', env, status=n)
    if (n == 0) then
      path = trim(env)
    else
      path = '../tests/fixtures/values.tsv'
    end if
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    call check(ios == 0, 'fixture file opens: ' // path)
    if (ios /= 0) return
    rows = 0
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#' .or. line(1:9) == 'function' // achar(9)) cycle
      call split(trim(line), achar(9), f, np)
      if (np < 5) cycle
      ! A row with an error kind has no value; the rejection tests cover the errors.
      if (len_trim(f(3)%s) > 0) cycle
      rows = rows + 1
      call replay_row(f)
    end do
    close (u)
    call check(rows > 50, 'many fixture rows were replayed')
    call test_event_fixtures(path)
  end subroutine test_fixtures

  ! Given the event shape fixtures next to the value fixtures, each result agrees within 1024 epsilons.
  subroutine test_event_fixtures(values_path)
    character(len=*), intent(in) :: values_path
    character(len=200000), save :: line
    character(len=:), allocatable :: path
    integer :: u, ios, np, rows, n, ring
    type(str), allocatable :: f(:), a(:)
    real(dp), allocatable :: mom(:), want(:), got(:), s(:), l(:)
    real(dp) :: tol, v
    type(hs_error) :: err
    n = len_trim(values_path)
    path = values_path(1:n - len('values.tsv')) // 'event_shapes.tsv'
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    call check(ios == 0, 'event shape fixture file opens: ' // path)
    if (ios /= 0) return
    rows = 0
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#' .or. line(1:9) == 'function' // achar(9)) cycle
      call split(trim(line), achar(9), f, np)
      if (np < 5) cycle
      rows = rows + 1
      if (len_trim(f(3)%s) > 0) then
        call split(f(2)%s, ';', a, np)
        mom = numbers(a(1)%s)
        if (f(1)%s == 'event_isotropy') then
          ring = nint(num(a(2)%s))
          call hs_event_isotropy(reshape(mom, [3, size(mom) / 3]), ring, v, err)
        else if (f(1)%s == 'thrust') then
          call hs_thrust(reshape(mom, [3, size(mom) / 3]), s, err)
        else
          call hs_sphericity(reshape(mom, [3, size(mom) / 3]), s, err)
          call check(err%kind == 1, 'sphericity error row')
          call hs_linear_tensor(reshape(mom, [3, size(mom) / 3]), l, err)
        end if
        call check(err%kind == 1, 'event shape error row ' // f(1)%s)
        cycle
      end if
      want = numbers(f(4)%s)
      tol = 1024 * epsilon(1.0_dp) * num(f(5)%s)
      if (f(1)%s == 'event_isotropy') then
        call split(f(2)%s, ';', a, np)
        mom = numbers(a(1)%s)
        ring = nint(num(a(2)%s))
        call hs_event_isotropy(reshape(mom, [3, size(mom) / 3]), ring, v, err)
        got = [v]
      else
        mom = numbers(f(2)%s)
        if (f(1)%s == 'thrust') then
          call hs_thrust(reshape(mom, [3, size(mom) / 3]), s, err)
          got = [s(1), s(5), s(9)]
        else
          call hs_sphericity(reshape(mom, [3, size(mom) / 3]), s, err)
          call hs_linear_tensor(reshape(mom, [3, size(mom) / 3]), l, err)
          got = [s(1:2), l(1:2), s(3:5), l(3:5)]
        end if
      end if
      call check(err%kind == 0 .and. close_to(got, want, tol), 'event shape fixture ' // f(1)%s)
    end do
    close (u)
    call check(rows > 10, 'event shape fixture rows were replayed')
  end subroutine test_event_fixtures

  subroutine test_functions()
    real(dp) :: x(4), k(3), sd(4), turns(32), p(3), s3(3), v, u, w, vv(2), r2(2), r2s(2), mode
    real(dp), allocatable :: a(:), b(:), c(:), d(:), aw(:), tw(:)
    real(dp) :: mom(3, 2), msd(3, 2), em(3, 3), es(3, 3)
    integer(8) :: sl, nw
    integer :: i
    type(hs_error) :: err
    x = [1.0_dp, 2.0_dp, 3.0_dp, 2.0_dp]
    k = [0.25_dp, 0.5_dp, 0.25_dp]
    sd = 0.1_dp
    p = [0.0_dp, 1.0_dp, 0.5_dp]
    s3 = 0.01_dp
    do i = 1, 32
      turns(i) = real(nint(cos(0.5_dp * acos(-1.0_dp) * real(i - 1, dp))), dp)
    end do

    call hs_smear_scratch_len(4, 1.0_dp, 0.5_dp, sl, err)
    call check(err%kind == 0 .and. sl > 0, 'smear_scratch_len')
    call hs_smear_kernel_scratch_len(4, 3, sl, err)
    call check(err%kind == 0 .and. sl > 0, 'smear_kernel_scratch_len')
    call hs_compound_poisson_scratch_len(8, 3, sl, err)
    call check(err%kind == 0 .and. sl > 0, 'compound_poisson_scratch_len')

    call hs_smear(x, 1.0_dp, 0.5_dp, a, err)
    call hs_smear(x, 1.0_dp, 0.5_dp, b, err, std_dev=sd, out_std_dev=c)
    call check(err%kind == 0 .and. all(a == b) .and. all(c >= 0), 'smear with std_dev has the same value')
    call hs_smear_kernel(x, k, a, err)
    call hs_smear_kernel(x, k, b, err, std_dev=sd, out_std_dev=c)
    call check(err%kind == 0 .and. all(a == b) .and. all(c >= 0), 'smear_kernel with std_dev')
    call hs_wiener_deconvolve(x, [1.0_dp, 0.0_dp, 0.0_dp, 0.0_dp], sd, [1.0_dp, 1.0_dp, 1.0_dp, 1.0_dp], a, err)
    call hs_wiener_deconvolve(x, [1.0_dp, 0.0_dp, 0.0_dp, 0.0_dp], sd, [1.0_dp, 1.0_dp, 1.0_dp, 1.0_dp], b, err, &
                              std_dev=sd, out_std_dev=c)
    call check(err%kind == 0 .and. all(a == b), 'wiener_deconvolve with std_dev')
    call hs_jet_image_filter(x, [2, 2], [1.0_dp], [1, 1], a, err)
    call hs_jet_image_filter(x, [2, 2], [1.0_dp], [1, 1], b, err, std_dev=sd, out_std_dev=c)
    call check(err%kind == 0 .and. all(a == b) .and. all(a == x), 'jet_image_filter with std_dev')
    mom = reshape([1.0_dp, 0.0_dp, 0.0_dp, 0.0_dp, 1.0_dp, 0.0_dp], [3, 2])
    msd = 0.1_dp
    call hs_fox_wolfram(mom, 7, a, err)
    call hs_fox_wolfram(mom, 7, b, err, std_dev=msd, out_std_dev=c)
    call check(err%kind == 0 .and. size(a) == 7 .and. all(a == b), 'fox_wolfram with std_dev')
    em = reshape([1.0_dp, 2.0_dp, 3.0_dp, -1.0_dp, 0.5_dp, 2.0_dp, 0.2_dp, -1.0_dp, 1.0_dp], [3, 3])
    es = 0.01_dp
    call hs_thrust(em, a, err)
    call hs_thrust(em, b, err, std_dev=es, out_std_dev=c)
    call check(err%kind == 0 .and. size(a) == 12 .and. all(a == b) .and. size(c) == 1, 'thrust with std_dev')
    call hs_sphericity(em, a, err)
    call hs_sphericity(em, b, err, std_dev=es, out_std_dev=c)
    call check(err%kind == 0 .and. size(a) == 5 .and. all(a == b) .and. size(c) == 2, 'sphericity with std_dev')
    call hs_linear_tensor(em, a, err)
    call hs_linear_tensor(em, b, err, std_dev=es, out_std_dev=c)
    call check(err%kind == 0 .and. size(a) == 5 .and. all(a == b) .and. size(c) == 2, 'linear_tensor with std_dev')
    call hs_thrust(reshape([1.0_dp, 0.0_dp, 0.0_dp, 0.0_dp], [2, 2]), a, err)
    call check(err%kind == HS_LENGTH, 'thrust with two components is rejected')
    call hs_event_isotropy(em, 0, v, err)
    call check(err%kind /= 0, 'event_isotropy with ring_points 0 is rejected')
    call hs_event_isotropy(em, 8, v, err)
    call check(err%kind == 0 .and. v > 0.0_dp, 'event_isotropy of three momenta')
    call hs_event_isotropy_work_len(3, nw, err)
    call check(err%kind == 0 .and. nw == 6, 'event_isotropy_work_len is two for each particle')
    call hs_compound_poisson(0.5_dp, [0.0_dp, 0.5_dp, 0.5_dp], 6, a, err)
    call hs_compound_poisson(0.5_dp, [0.0_dp, 0.5_dp, 0.5_dp], 6, b, err, std_dev=[0.01_dp, 0.01_dp, 0.01_dp], &
                             std_mean=0.1_dp, out_std_dev=c)
    call check(err%kind == 0 .and. all(a == b) .and. all(c >= 0), 'compound_poisson with std_dev')
    call hs_beam_tune(turns, v, err)
    call hs_beam_tune(turns, u, err, std_dev=[0.01_dp], tune_std=w)
    call check(err%kind == 0 .and. v == u .and. w >= 0, 'beam_tune with std_dev')
    call check(abs(v - 0.25_dp) < 1.0e-3_dp, 'beam_tune of a period-four signal')
    call hs_langaus_pdf(0.5_dp, p, v, err)
    call hs_langaus_pdf(0.5_dp, p, u, err, std_dev=s3, uncertainty=w)
    call check(err%kind == 0 .and. v == u .and. w >= 0, 'langaus_pdf with std_dev')
    call hs_langaus_cdf(0.5_dp, p, v, err)
    call hs_langaus_cdf(0.5_dp, p, u, err, std_dev=s3, uncertainty=w)
    call check(err%kind == 0 .and. v == u .and. w >= 0 .and. v > 0 .and. v < 1, 'langaus_cdf with std_dev')
    call hs_langaus_mode(p, mode, err)
    call hs_langaus_pdf(mode, p, v, err)
    call hs_langaus_pdf(mode + 0.1_dp, p, u, err)
    call hs_langaus_pdf(mode - 0.1_dp, p, w, err)
    call check(v >= u .and. v >= w, 'langaus_mode is a maximum')
    call hs_optimal_filter([1.0_dp / 3, 4.0_dp / 9, 1.0_dp / 3], [0.0_dp, 0.5_dp, 0.3125_dp], &
         [1.0_dp, 0.3_dp, 0.1_dp, 0.3_dp, 1.0_dp, 0.3_dp, 0.1_dp, 0.3_dp, 1.0_dp], aw, tw, vv, err)
    call check(err%kind == 0 .and. size(aw) == 3 .and. all(vv > 0), 'optimal_filter')
    call hs_apply_filter([1.0_dp, 2.0_dp, 3.0_dp], aw, tw, r2, err)
    call hs_apply_filter([1.0_dp, 2.0_dp, 3.0_dp], aw, tw, r2s, err, std_dev=[0.1_dp], result_std=vv)
    call check(err%kind == 0 .and. all(r2 == r2s) .and. all(vv >= 0), 'apply_filter with std_dev')
    call hs_density_at(one, 0.0_dp, hs_limits(), v, u, err)
    d = [v]
  end subroutine test_functions

  subroutine test_errors()
    real(dp) :: x(4), v, e
    real(dp), allocatable :: a(:), b(:)
    type(hs_error) :: err
    x = [1.0_dp, 2.0_dp, 3.0_dp, 2.0_dp]
    call hs_smear(x, 0.0_dp, 1.0_dp, a, err)
    call check(err%kind /= 0 .and. trim(err%name) == 'step' .and. len_trim(err%reason) > 0, 'smear step 0 is rejected')
    call check(size(a) == 0, 'a rejected call gives an empty output')
    call hs_smear([1.0_dp], 1.0_dp, 0.0_dp, a, err)
    call check(err%kind == 0 .and. a(1) == 1.0_dp, 'the process goes on after an error')
    call hs_smear(x, 1.0_dp, 0.5_dp, a, err, std_dev=[-1.0_dp])
    call check(err%kind == HS_INVALID, 'a negative std_dev is rejected')
    call hs_smear(x, 1.0_dp, 0.5_dp, a, err, std_dev=[0.1_dp])
    call check(err%kind == HS_INVALID, 'std_dev without out_std_dev is rejected')
    call hs_beam_tune([1.0_dp], v, err)
    call check(err%kind /= 0 .and. trim(err%name) == 'turns', 'beam_tune with one sample is rejected')
    call hs_jet_image_filter(x, [3, 3], [1.0_dp], [1, 1], a, err)
    call check(err%kind /= 0, 'jet_image_filter with a wrong shape is rejected')
    call hs_fox_wolfram(reshape([1.0_dp, 0.0_dp, 0.0_dp, 0.0_dp], [2, 2]), 7, a, err)
    call check(err%kind == HS_LENGTH, 'fox_wolfram with two components is rejected')
    call hs_compound_poisson(0.5_dp, [0.0_dp, 1.0_dp], 4, a, err, std_mean=0.1_dp)
    call check(err%kind == HS_INVALID, 'std_mean without std_dev is rejected')
    call hs_transverse_momentum(bfun, 0.0_dp, 0.001_dp, 16, v, e, err)
    call check(err%kind /= 0, 'transverse_momentum with q 0 is rejected')
    call hs_smear(x, 1.0_dp, 0.5_dp, b, err)
    call check(err%kind == 0, 'the library works after the errors')
  end subroutine test_errors

end module check_support

program run_checks
  use check_support
  implicit none
  call test_fixtures()
  call test_functions()
  call test_errors()
  print '(a,i0,a,i0,a)', 'hepspectral fortran: ', checks - failures, ' of ', checks, ' checks passed'
  if (failures /= 0) error stop 1
end program run_checks
