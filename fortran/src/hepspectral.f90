! Fortran binding of the f64 C library of capi/ (header capi/include/ricemath_hep_spectral.h).
! Every routine ends with an `err` output. err%kind is 0 on success. A rejected call never stops the program.
! An optional std_dev argument turns on the uncertainty form (the _u function of the C library).
module hepspectral
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: hs_dp = c_double
  integer, parameter, public :: HS_OK = 0, HS_INVALID = 1, HS_LENGTH = 2, HS_OVERFLOW = 3, HS_NULL = 4, HS_INTERNAL = 5

  type, public :: hs_error
    integer :: kind = 0
    character(len=64) :: name = ''
    character(len=192) :: reason = ''
  end type hs_error

  type, public :: hs_limits
    real(c_double) :: tolerance = 1.0e-8_c_double
    real(c_double) :: t_max = 1.0e8_c_double
    integer :: max_panels = 200000
  end type hs_limits

  abstract interface
    function hs_phi(t) result(r)
      import :: c_double
      real(c_double), intent(in) :: t
      complex(c_double) :: r
    end function hs_phi
    function hs_integrand(b) result(r)
      import :: c_double
      real(c_double), intent(in) :: b
      real(c_double) :: r
    end function hs_integrand
  end interface
  public :: hs_phi, hs_integrand

  ! ---- C types of the header ----
  type, bind(c) :: detail_c
    integer(c_int32_t) :: kind
    character(kind=c_char) :: name(64)
    character(kind=c_char) :: reason(192)
    integer(c_size_t) :: name_len
    integer(c_size_t) :: reason_len
  end type detail_c
  type, bind(c) :: input64
    type(c_ptr) :: data
    integer(c_size_t) :: length
  end type input64
  type, bind(c) :: output64
    type(c_ptr) :: data
    type(c_ptr) :: staging
    integer(c_size_t) :: length
  end type output64
  type, bind(c) :: langaus64
    real(c_double) :: location, width, sigma
  end type langaus64
  type, bind(c) :: limits64
    real(c_double) :: tolerance, t_max
    integer(c_size_t) :: max_panels
  end type limits64
  type, bind(c) :: pair64
    real(c_double) :: first, second
  end type pair64
  type, bind(c) :: quad64
    type(pair64) :: value, std_dev
  end type quad64

  type, bind(c) :: langaus_pdf64
    real(c_double) :: x
    type(langaus64) :: parameters
    type(c_ptr) :: result
  end type langaus_pdf64
  type, bind(c) :: langaus_pdf_u64
    real(c_double) :: x
    type(langaus64) :: parameters, std_dev
    type(c_ptr) :: result
  end type langaus_pdf_u64
  type, bind(c) :: langaus_mode64
    type(langaus64) :: parameters
    type(c_ptr) :: result
  end type langaus_mode64
  type, bind(c) :: fox_wolfram64
    type(input64) :: momenta
    type(output64) :: out
  end type fox_wolfram64
  type, bind(c) :: fox_wolfram_u64
    type(input64) :: momenta, std_dev
    type(output64) :: out, out_std_dev
  end type fox_wolfram_u64
  type, bind(c) :: shape64
    type(input64) :: momenta
    type(c_ptr) :: out
  end type shape64
  type, bind(c) :: shape_u64
    type(input64) :: momenta, std_dev
    type(c_ptr) :: out, out_std_dev
  end type shape_u64
  type, bind(c) :: iso_len64
    integer(c_size_t) :: particles
    type(c_ptr) :: result
  end type iso_len64
  type, bind(c) :: iso64
    type(input64) :: momenta
    integer(c_size_t) :: ring_points
    type(c_ptr) :: work
    integer(c_size_t) :: work_len
    type(c_ptr) :: out
  end type iso64
  type, bind(c) :: jet64
    type(input64) :: image
    integer(c_size_t) :: shape(2)
    type(input64) :: kernel
    integer(c_size_t) :: kernel_shape(2)
    type(output64) :: out, scratch
  end type jet64
  type, bind(c) :: jet_u64
    type(input64) :: image, std_dev
    integer(c_size_t) :: shape(2)
    type(input64) :: kernel
    integer(c_size_t) :: kernel_shape(2)
    type(output64) :: out, out_std_dev, scratch
  end type jet_u64
  type, bind(c) :: inversion64
    type(c_funptr) :: phi
    type(c_ptr) :: context
    real(c_double) :: x
    type(limits64) :: limits
    type(c_ptr) :: result
  end type inversion64
  type, bind(c) :: len2_64
    integer(c_size_t) :: n, second
    type(c_ptr) :: result
  end type len2_64
  type, bind(c) :: smear_len64
    integer(c_size_t) :: n
    real(c_double) :: step, resolution
    type(c_ptr) :: result
  end type smear_len64
  type, bind(c) :: cp64
    real(c_double) :: mean
    type(input64) :: single
    type(output64) :: out, scratch
  end type cp64
  type, bind(c) :: cp_panjer64
    real(c_double) :: mean
    type(input64) :: single
    type(output64) :: out
  end type cp_panjer64
  type, bind(c) :: cp_u64
    real(c_double) :: mean
    type(input64) :: single
    real(c_double) :: std_mean
    type(input64) :: std_single
    type(output64) :: out, out_std_dev, scratch
  end type cp_u64
  type, bind(c) :: optimal64
    type(input64) :: pulse, slope, covariance
    type(output64) :: amplitude_weights, time_weights, work
    type(c_ptr) :: result
  end type optimal64
  type, bind(c) :: apply64
    type(input64) :: samples, amplitude_weights, time_weights
    type(c_ptr) :: result
  end type apply64
  type, bind(c) :: apply_u64
    type(input64) :: samples, amplitude_weights, time_weights, std_dev
    type(c_ptr) :: result
  end type apply_u64
  type, bind(c) :: smear64
    type(input64) :: density
    real(c_double) :: step, resolution
    type(output64) :: out, scratch
  end type smear64
  type, bind(c) :: smear_kernel64
    type(input64) :: density, kernel
    type(output64) :: out, scratch
  end type smear_kernel64
  type, bind(c) :: smear_u64
    type(input64) :: density, std_dev
    real(c_double) :: step, resolution
    type(output64) :: out, out_std_dev, scratch
  end type smear_u64
  type, bind(c) :: smear_kernel_u64
    type(input64) :: density, std_dev, kernel
    type(output64) :: out, out_std_dev, scratch
  end type smear_kernel_u64
  type, bind(c) :: transverse64
    type(c_funptr) :: f
    type(c_ptr) :: context
    real(c_double) :: q, step
    integer(c_size_t) :: terms
    type(c_ptr) :: result
  end type transverse64
  type, bind(c) :: beam64
    type(input64) :: turns
    type(output64) :: work
    type(c_ptr) :: result
  end type beam64
  type, bind(c) :: beam_u64
    type(input64) :: turns, std_dev
    type(output64) :: work
    type(c_ptr) :: result
  end type beam_u64
  type, bind(c) :: wiener64
    type(input64) :: data, response, noise_power, signal_power
    type(output64) :: out, scratch
  end type wiener64
  type, bind(c) :: wiener_u64
    type(input64) :: data, response, noise_power, signal_power, std_dev
    type(output64) :: out, out_std_dev, scratch
  end type wiener_u64

  interface
    function c_langaus_pdf(a, d) bind(c, name='rm_hepspectral_langaus_pdf') result(st)
      import; type(langaus_pdf64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_langaus_cdf(a, d) bind(c, name='rm_hepspectral_langaus_cdf') result(st)
      import; type(langaus_pdf64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_langaus_pdf_u(a, d) bind(c, name='rm_hepspectral_langaus_pdf_u') result(st)
      import; type(langaus_pdf_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_langaus_cdf_u(a, d) bind(c, name='rm_hepspectral_langaus_cdf_u') result(st)
      import; type(langaus_pdf_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_langaus_mode(a, d) bind(c, name='rm_hepspectral_langaus_mode') result(st)
      import; type(langaus_mode64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_fox_wolfram(a, d) bind(c, name='rm_hepspectral_fox_wolfram') result(st)
      import; type(fox_wolfram64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_fox_wolfram_u(a, d) bind(c, name='rm_hepspectral_fox_wolfram_u') result(st)
      import; type(fox_wolfram_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_thrust(a, d) bind(c, name='rm_hepspectral_thrust') result(st)
      import; type(shape64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_thrust_u(a, d) bind(c, name='rm_hepspectral_thrust_u') result(st)
      import; type(shape_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_sphericity(a, d) bind(c, name='rm_hepspectral_sphericity') result(st)
      import; type(shape64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_sphericity_u(a, d) bind(c, name='rm_hepspectral_sphericity_u') result(st)
      import; type(shape_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_linear_tensor(a, d) bind(c, name='rm_hepspectral_linear_tensor') result(st)
      import; type(shape64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_linear_tensor_u(a, d) bind(c, name='rm_hepspectral_linear_tensor_u') result(st)
      import; type(shape_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_iso_len(a, d) bind(c, name='rm_hepspectral_event_isotropy_work_len') result(st)
      import; type(iso_len64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_iso(a, d) bind(c, name='rm_hepspectral_event_isotropy') result(st)
      import; type(iso64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_jet(a, d) bind(c, name='rm_hepspectral_jet_image_filter') result(st)
      import; type(jet64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_jet_u(a, d) bind(c, name='rm_hepspectral_jet_image_filter_u') result(st)
      import; type(jet_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_density_at(a, d) bind(c, name='rm_hepspectral_density_at') result(st)
      import; type(inversion64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_distribution_at(a, d) bind(c, name='rm_hepspectral_distribution_at') result(st)
      import; type(inversion64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_cp_scratch_len(a, d) bind(c, name='rm_hepspectral_compound_poisson_scratch_len') result(st)
      import; type(len2_64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_cp(a, d) bind(c, name='rm_hepspectral_compound_poisson') result(st)
      import; type(cp64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_cp_panjer(a, d) bind(c, name='rm_hepspectral_compound_poisson_panjer') result(st)
      import; type(cp_panjer64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_cp_u(a, d) bind(c, name='rm_hepspectral_compound_poisson_u') result(st)
      import; type(cp_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_optimal(a, d) bind(c, name='rm_hepspectral_optimal_filter') result(st)
      import; type(optimal64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_apply(a, d) bind(c, name='rm_hepspectral_apply_filter') result(st)
      import; type(apply64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_apply_u(a, d) bind(c, name='rm_hepspectral_apply_filter_u') result(st)
      import; type(apply_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_smear_len(a, d) bind(c, name='rm_hepspectral_smear_scratch_len') result(st)
      import; type(smear_len64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_smear_kernel_len(a, d) bind(c, name='rm_hepspectral_smear_kernel_scratch_len') result(st)
      import; type(len2_64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_smear(a, d) bind(c, name='rm_hepspectral_smear') result(st)
      import; type(smear64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_smear_kernel(a, d) bind(c, name='rm_hepspectral_smear_kernel') result(st)
      import; type(smear_kernel64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_smear_u(a, d) bind(c, name='rm_hepspectral_smear_u') result(st)
      import; type(smear_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_smear_kernel_u(a, d) bind(c, name='rm_hepspectral_smear_kernel_u') result(st)
      import; type(smear_kernel_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_transverse(a, d) bind(c, name='rm_hepspectral_transverse_momentum') result(st)
      import; type(transverse64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_beam(a, d) bind(c, name='rm_hepspectral_beam_tune') result(st)
      import; type(beam64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_beam_u(a, d) bind(c, name='rm_hepspectral_beam_tune_u') result(st)
      import; type(beam_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_wiener(a, d) bind(c, name='rm_hepspectral_wiener_deconvolve') result(st)
      import; type(wiener64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
    function c_wiener_u(a, d) bind(c, name='rm_hepspectral_wiener_deconvolve_u') result(st)
      import; type(wiener_u64), value :: a; type(detail_c) :: d; integer(c_int32_t) :: st
    end function
  end interface

  ! Output buffer pair: the C library wants a data array and a staging array of the same length.
  type :: obuf
    real(c_double), allocatable :: d(:), s(:)
    integer :: n = 0
  end type obuf

  ! The callback of the running call. The binding is not thread safe for density_at,
  ! distribution_at and transverse_momentum.
  procedure(hs_phi), pointer, save :: active_phi => null()
  procedure(hs_integrand), pointer, save :: active_f => null()

  public :: hs_smear_scratch_len, hs_smear_kernel_scratch_len, hs_compound_poisson_scratch_len
  public :: hs_smear, hs_smear_kernel, hs_langaus_pdf, hs_langaus_cdf, hs_langaus_mode
  public :: hs_fox_wolfram, hs_jet_image_filter, hs_compound_poisson, hs_compound_poisson_panjer
  public :: hs_wiener_deconvolve, hs_optimal_filter, hs_apply_filter, hs_beam_tune
  public :: hs_thrust, hs_sphericity, hs_linear_tensor, hs_event_isotropy, hs_event_isotropy_work_len
  public :: hs_density_at, hs_distribution_at, hs_transverse_momentum

contains

  ! ---- helpers ----
  subroutine finish(st, d, err)
    integer(c_int32_t), intent(in) :: st
    type(detail_c), intent(in) :: d
    type(hs_error), intent(inout) :: err
    integer :: i, n
    err%kind = int(st)
    if (st == 0) return
    n = int(min(d%name_len, 64_c_size_t))
    err%name = ''
    do i = 1, n
      err%name(i:i) = d%name(i)
    end do
    n = int(min(d%reason_len, 192_c_size_t))
    err%reason = ''
    do i = 1, n
      err%reason(i:i) = d%reason(i)
    end do
  end subroutine finish

  subroutine fail(err, kind, name, reason)
    type(hs_error), intent(inout) :: err
    integer, intent(in) :: kind
    character(len=*), intent(in) :: name, reason
    err%kind = kind
    err%name = name
    err%reason = reason
  end subroutine fail

  function mk_in(a, n) result(r)
    real(c_double), target, intent(in) :: a(*)
    integer, intent(in) :: n
    type(input64) :: r
    r%data = c_loc(a(1))
    r%length = int(n, c_size_t)
  end function mk_in

  ! The C library counts vectors of three numbers, not numbers.
  function mk_tri(a, nvec) result(r)
    real(c_double), target, intent(in) :: a(3, *)
    integer, intent(in) :: nvec
    type(input64) :: r
    r%data = c_loc(a(1, 1))
    r%length = int(nvec, c_size_t)
  end function mk_tri

  subroutine ob_init(b, n)
    type(obuf), intent(inout) :: b
    integer, intent(in) :: n
    if (allocated(b%d)) deallocate(b%d)
    if (allocated(b%s)) deallocate(b%s)
    allocate(b%d(max(n, 1)), b%s(max(n, 1)))
    b%d = 0.0_c_double
    b%s = 0.0_c_double
    b%n = n
  end subroutine ob_init

  function mk_out(b) result(o)
    type(obuf), target, intent(inout) :: b
    type(output64) :: o
    o%data = c_loc(b%d(1))
    o%staging = c_loc(b%s(1))
    o%length = int(b%n, c_size_t)
  end function mk_out

  ! A std_dev array and its output must come together.
  function pair_ok(has_sd, has_out, err) result(ok)
    logical, intent(in) :: has_sd, has_out
    type(hs_error), intent(inout) :: err
    logical :: ok
    ok = .true.
    if (has_sd .and. .not. has_out) then
      call fail(err, HS_INVALID, 'out_std_dev', 'is needed when std_dev is given')
      ok = .false.
    end if
  end function pair_ok

  function std_ok(sd, name, err) result(ok)
    real(c_double), intent(in) :: sd(:)
    character(len=*), intent(in) :: name
    type(hs_error), intent(inout) :: err
    logical :: ok
    ok = .true.
    if (size(sd) == 0) then
      call fail(err, HS_INVALID, name, 'must not be empty')
      ok = .false.
    else if (any(.not. (sd >= 0.0_c_double)) .or. any(sd > huge(1.0_c_double))) then
      call fail(err, HS_INVALID, name, 'must be finite and not negative')
      ok = .false.
    end if
  end function std_ok

  ! ---- scratch lengths ----
  subroutine hs_smear_scratch_len(n, step, resolution, length, err)
    integer, intent(in) :: n
    real(c_double), intent(in) :: step, resolution
    integer(c_size_t), intent(out) :: length
    type(hs_error), intent(out) :: err
    integer(c_size_t), target :: v
    type(detail_c) :: d
    type(smear_len64) :: a
    v = 0; length = 0
    if (n < 0) then
      call fail(err, HS_INVALID, 'n', 'must not be negative'); return
    end if
    a = smear_len64(int(n, c_size_t), step, resolution, c_loc(v))
    call finish(c_smear_len(a, d), d, err)
    if (err%kind == 0) length = v
  end subroutine hs_smear_scratch_len

  subroutine hs_smear_kernel_scratch_len(n, kernel_len, length, err)
    integer, intent(in) :: n, kernel_len
    integer(c_size_t), intent(out) :: length
    type(hs_error), intent(out) :: err
    integer(c_size_t), target :: v
    type(detail_c) :: d
    v = 0; length = 0
    if (n < 0 .or. kernel_len < 0) then
      call fail(err, HS_INVALID, 'n', 'must not be negative'); return
    end if
    call finish(c_smear_kernel_len(len2_64(int(n, c_size_t), int(kernel_len, c_size_t), c_loc(v)), d), d, err)
    if (err%kind == 0) length = v
  end subroutine hs_smear_kernel_scratch_len

  subroutine hs_compound_poisson_scratch_len(n, single_len, length, err)
    integer, intent(in) :: n, single_len
    integer(c_size_t), intent(out) :: length
    type(hs_error), intent(out) :: err
    integer(c_size_t), target :: v
    type(detail_c) :: d
    v = 0; length = 0
    if (n < 0 .or. single_len < 0) then
      call fail(err, HS_INVALID, 'n', 'must not be negative'); return
    end if
    call finish(c_cp_scratch_len(len2_64(int(n, c_size_t), int(single_len, c_size_t), c_loc(v)), d), d, err)
    if (err%kind == 0) length = v
  end subroutine hs_compound_poisson_scratch_len

  ! ---- smear ----
  subroutine hs_smear(density, step, resolution, out, err, std_dev, out_std_dev)
    real(c_double), contiguous, target, intent(in) :: density(:)
    real(c_double), intent(in) :: step, resolution
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:)
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    type(obuf), target :: o, e, s
    type(detail_c) :: d
    integer(c_size_t) :: sl
    integer :: n
    n = size(density)
    allocate(out(0))
    if (.not. pair_ok(present(std_dev), present(out_std_dev), err)) return
    if (present(out_std_dev)) allocate(out_std_dev(0))
    call hs_smear_scratch_len(n, step, resolution, sl, err)
    if (err%kind /= 0) return
    call ob_init(o, n); call ob_init(e, n); call ob_init(s, int(sl))
    if (present(std_dev)) then
      if (.not. std_ok(std_dev, 'std_dev', err)) return
      call finish(c_smear_u(smear_u64(mk_in(density, n), mk_in(std_dev, size(std_dev)), step, resolution, &
                            mk_out(o), mk_out(e), mk_out(s)), d), d, err)
      if (err%kind == 0) then
        out = o%d(1:n); out_std_dev = e%d(1:n)
      end if
    else
      call finish(c_smear(smear64(mk_in(density, n), step, resolution, mk_out(o), mk_out(s)), d), d, err)
      if (err%kind == 0) out = o%d(1:n)
    end if
  end subroutine hs_smear

  subroutine hs_smear_kernel(density, kernel, out, err, std_dev, out_std_dev)
    real(c_double), contiguous, target, intent(in) :: density(:), kernel(:)
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:)
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    type(obuf), target :: o, e, s
    type(detail_c) :: d
    integer(c_size_t) :: sl
    integer :: n
    n = size(density)
    allocate(out(0))
    if (.not. pair_ok(present(std_dev), present(out_std_dev), err)) return
    if (present(out_std_dev)) allocate(out_std_dev(0))
    call hs_smear_kernel_scratch_len(n, size(kernel), sl, err)
    if (err%kind /= 0) return
    call ob_init(o, n); call ob_init(e, n); call ob_init(s, int(sl))
    if (present(std_dev)) then
      if (.not. std_ok(std_dev, 'std_dev', err)) return
      call finish(c_smear_kernel_u(smear_kernel_u64(mk_in(density, n), mk_in(std_dev, size(std_dev)), &
                                   mk_in(kernel, size(kernel)), mk_out(o), mk_out(e), mk_out(s)), d), d, err)
      if (err%kind == 0) then
        out = o%d(1:n); out_std_dev = e%d(1:n)
      end if
    else
      call finish(c_smear_kernel(smear_kernel64(mk_in(density, n), mk_in(kernel, size(kernel)), &
                                 mk_out(o), mk_out(s)), d), d, err)
      if (err%kind == 0) out = o%d(1:n)
    end if
  end subroutine hs_smear_kernel

  ! ---- langaus ----
  function lang(p) result(r)
    real(c_double), intent(in) :: p(3)
    type(langaus64) :: r
    r = langaus64(p(1), p(2), p(3))
  end function lang

  subroutine langaus_any(cdf, x, parameters, value, err, std_dev, uncertainty)
    logical, intent(in) :: cdf
    real(c_double), intent(in) :: x, parameters(3)
    real(c_double), intent(out) :: value
    type(hs_error), intent(out) :: err
    real(c_double), intent(in), optional :: std_dev(3)
    real(c_double), intent(out), optional :: uncertainty
    real(c_double), target :: v
    type(pair64), target :: p
    type(detail_c) :: d
    value = 0.0_c_double
    if (present(uncertainty)) uncertainty = 0.0_c_double
    if (present(std_dev)) then
      if (.not. present(uncertainty)) then
        call fail(err, HS_INVALID, 'uncertainty', 'is needed when std_dev is given'); return
      end if
      if (.not. std_ok(std_dev, 'std_dev', err)) return
      p = pair64(0.0_c_double, 0.0_c_double)
      if (cdf) then
        call finish(c_langaus_cdf_u(langaus_pdf_u64(x, lang(parameters), lang(std_dev), c_loc(p)), d), d, err)
      else
        call finish(c_langaus_pdf_u(langaus_pdf_u64(x, lang(parameters), lang(std_dev), c_loc(p)), d), d, err)
      end if
      if (err%kind == 0) then
        value = p%first; uncertainty = p%second
      end if
    else
      v = 0.0_c_double
      if (cdf) then
        call finish(c_langaus_cdf(langaus_pdf64(x, lang(parameters), c_loc(v)), d), d, err)
      else
        call finish(c_langaus_pdf(langaus_pdf64(x, lang(parameters), c_loc(v)), d), d, err)
      end if
      if (err%kind == 0) value = v
    end if
  end subroutine langaus_any

  subroutine hs_langaus_pdf(x, parameters, value, err, std_dev, uncertainty)
    real(c_double), intent(in) :: x, parameters(3)
    real(c_double), intent(out) :: value
    type(hs_error), intent(out) :: err
    real(c_double), intent(in), optional :: std_dev(3)
    real(c_double), intent(out), optional :: uncertainty
    call langaus_any(.false., x, parameters, value, err, std_dev, uncertainty)
  end subroutine hs_langaus_pdf

  subroutine hs_langaus_cdf(x, parameters, value, err, std_dev, uncertainty)
    real(c_double), intent(in) :: x, parameters(3)
    real(c_double), intent(out) :: value
    type(hs_error), intent(out) :: err
    real(c_double), intent(in), optional :: std_dev(3)
    real(c_double), intent(out), optional :: uncertainty
    call langaus_any(.true., x, parameters, value, err, std_dev, uncertainty)
  end subroutine hs_langaus_cdf

  subroutine hs_langaus_mode(parameters, mode, err)
    real(c_double), intent(in) :: parameters(3)
    real(c_double), intent(out) :: mode
    type(hs_error), intent(out) :: err
    real(c_double), target :: v
    type(detail_c) :: d
    v = 0.0_c_double
    call finish(c_langaus_mode(langaus_mode64(lang(parameters), c_loc(v)), d), d, err)
    mode = 0.0_c_double
    if (err%kind == 0) mode = v
  end subroutine hs_langaus_mode

  ! ---- Fox-Wolfram moments. momenta(3, n): one column for each momentum vector. ----
  subroutine hs_fox_wolfram(momenta, moments, out, err, std_dev, out_std_dev)
    real(c_double), contiguous, target, intent(in) :: momenta(:, :)
    integer, intent(in) :: moments
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:, :)
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    type(obuf), target :: o, e
    type(detail_c) :: d
    allocate(out(0))
    if (size(momenta, 1) /= 3) then
      call fail(err, HS_LENGTH, 'momenta', 'each vector must have three components'); return
    end if
    if (moments < 0) then
      call fail(err, HS_INVALID, 'moments', 'must not be negative'); return
    end if
    if (.not. pair_ok(present(std_dev), present(out_std_dev), err)) return
    if (present(out_std_dev)) allocate(out_std_dev(0))
    call ob_init(o, moments); call ob_init(e, moments)
    if (present(std_dev)) then
      if (size(std_dev, 1) /= 3) then
        call fail(err, HS_LENGTH, 'std_dev', 'each vector must have three components'); return
      end if
      if (.not. std_ok(reshape(std_dev, [size(std_dev)]), 'std_dev', err)) return
      call finish(c_fox_wolfram_u(fox_wolfram_u64(mk_tri(momenta, size(momenta, 2)), mk_tri(std_dev, size(std_dev, 2)), &
                                  mk_out(o), mk_out(e)), d), d, err)
      if (err%kind == 0) then
        out = o%d(1:moments); out_std_dev = e%d(1:moments)
      end if
    else
      call finish(c_fox_wolfram(fox_wolfram64(mk_tri(momenta, size(momenta, 2)), mk_out(o)), d), d, err)
      if (err%kind == 0) out = o%d(1:moments)
    end if
  end subroutine hs_fox_wolfram


  ! ---- event shapes. momenta(3, n): one column for each momentum vector. ----
  ! which: 1 thrust (12 values, 1 uncertainty), 2 sphericity (5, 2), 3 linear tensor (5, 2).
  subroutine shape_any(which, momenta, out, err, std_dev, out_std_dev)
    integer, intent(in) :: which
    real(c_double), contiguous, target, intent(in) :: momenta(:, :)
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:, :)
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    real(c_double), target :: o(12), e(2)
    type(detail_c) :: d
    integer :: nout, nerr
    nout = merge(12, 5, which == 1)
    nerr = merge(1, 2, which == 1)
    o = 0.0_c_double; e = 0.0_c_double
    allocate(out(0))
    if (size(momenta, 1) /= 3) then
      call fail(err, HS_LENGTH, 'momenta', 'each vector must have three components'); return
    end if
    if (.not. pair_ok(present(std_dev), present(out_std_dev), err)) return
    if (present(out_std_dev)) allocate(out_std_dev(0))
    if (present(std_dev)) then
      if (size(std_dev, 1) /= 3) then
        call fail(err, HS_LENGTH, 'std_dev', 'each vector must have three components'); return
      end if
      if (.not. std_ok(reshape(std_dev, [size(std_dev)]), 'std_dev', err)) return
      select case (which)
      case (1)
        call finish(c_thrust_u(shape_u64(mk_tri(momenta, size(momenta, 2)), mk_tri(std_dev, size(std_dev, 2)), &
                               c_loc(o), c_loc(e)), d), d, err)
      case (2)
        call finish(c_sphericity_u(shape_u64(mk_tri(momenta, size(momenta, 2)), mk_tri(std_dev, size(std_dev, 2)), &
                                    c_loc(o), c_loc(e)), d), d, err)
      case default
        call finish(c_linear_tensor_u(shape_u64(mk_tri(momenta, size(momenta, 2)), mk_tri(std_dev, size(std_dev, 2)), &
                                      c_loc(o), c_loc(e)), d), d, err)
      end select
      if (err%kind == 0) then
        out = o(1:nout); out_std_dev = e(1:nerr)
      end if
    else
      select case (which)
      case (1)
        call finish(c_thrust(shape64(mk_tri(momenta, size(momenta, 2)), c_loc(o)), d), d, err)
      case (2)
        call finish(c_sphericity(shape64(mk_tri(momenta, size(momenta, 2)), c_loc(o)), d), d, err)
      case default
        call finish(c_linear_tensor(shape64(mk_tri(momenta, size(momenta, 2)), c_loc(o)), d), d, err)
      end select
      if (err%kind == 0) out = o(1:nout)
    end if
  end subroutine shape_any

  ! Thrust: out = [thrust, axis(3), major, major axis(3), minor, minor axis(3)]; out_std_dev = [thrust uncertainty].
  subroutine hs_thrust(momenta, out, err, std_dev, out_std_dev)
    real(c_double), contiguous, target, intent(in) :: momenta(:, :)
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:, :)
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    call shape_any(1, momenta, out, err, std_dev, out_std_dev)
  end subroutine hs_thrust

  ! Sphericity: out = [sphericity, aplanarity, eigenvalue 1, 2, 3]; out_std_dev has two items.
  subroutine hs_sphericity(momenta, out, err, std_dev, out_std_dev)
    real(c_double), contiguous, target, intent(in) :: momenta(:, :)
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:, :)
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    call shape_any(2, momenta, out, err, std_dev, out_std_dev)
  end subroutine hs_sphericity

  ! Linear tensor: out = [C, D, eigenvalue 1, 2, 3]; out_std_dev has two items.
  subroutine hs_linear_tensor(momenta, out, err, std_dev, out_std_dev)
    real(c_double), contiguous, target, intent(in) :: momenta(:, :)
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:, :)
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    call shape_any(3, momenta, out, err, std_dev, out_std_dev)
  end subroutine hs_linear_tensor

  subroutine hs_event_isotropy_work_len(particles, length, err)
    integer, intent(in) :: particles
    integer(c_size_t), intent(out) :: length
    type(hs_error), intent(out) :: err
    integer(c_size_t), target :: v
    type(detail_c) :: d
    v = 0; length = 0
    if (particles < 0) then
      call fail(err, HS_INVALID, 'particles', 'must not be negative'); return
    end if
    call finish(c_iso_len(iso_len64(int(particles, c_size_t), c_loc(v)), d), d, err)
    if (err%kind == 0) length = v
  end subroutine hs_event_isotropy_work_len

  ! Event isotropy in radians of the transverse plane against a ring of ring_points points.
  subroutine hs_event_isotropy(momenta, ring_points, value, err)
    real(c_double), contiguous, target, intent(in) :: momenta(:, :)
    integer, intent(in) :: ring_points
    real(c_double), intent(out) :: value
    type(hs_error), intent(out) :: err
    real(c_double), allocatable, target :: work(:)
    real(c_double), target :: v
    integer(c_size_t) :: n
    type(detail_c) :: d
    value = 0.0_c_double; v = 0.0_c_double
    if (size(momenta, 1) /= 3) then
      call fail(err, HS_LENGTH, 'momenta', 'each vector must have three components'); return
    end if
    if (ring_points < 0) then
      call fail(err, HS_INVALID, 'ring_points', 'must not be negative'); return
    end if
    call hs_event_isotropy_work_len(size(momenta, 2), n, err)
    if (err%kind /= 0) return
    allocate(work(max(int(n), 1)))
    work = 0.0_c_double
    call finish(c_iso(iso64(mk_tri(momenta, size(momenta, 2)), int(ring_points, c_size_t), c_loc(work(1)), n, &
                      c_loc(v)), d), d, err)
    if (err%kind == 0) value = v
  end subroutine hs_event_isotropy

  ! ---- jet image filter. image is flat, row after row; shape is (rows, columns). ----
  subroutine hs_jet_image_filter(image, shape, kernel, kernel_shape, out, err, std_dev, out_std_dev)
    real(c_double), contiguous, target, intent(in) :: image(:), kernel(:)
    integer, intent(in) :: shape(2), kernel_shape(2)
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:)
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    type(obuf), target :: o, e, s
    type(detail_c) :: d
    integer(c_size_t) :: sh(2), ks(2)
    integer :: n
    n = size(image)
    allocate(out(0))
    if (any(shape < 0) .or. any(kernel_shape < 0)) then
      call fail(err, HS_INVALID, 'shape', 'must not be negative'); return
    end if
    if (.not. pair_ok(present(std_dev), present(out_std_dev), err)) return
    if (present(out_std_dev)) allocate(out_std_dev(0))
    sh = int(shape, c_size_t); ks = int(kernel_shape, c_size_t)
    call ob_init(o, n); call ob_init(e, n); call ob_init(s, shape(2))
    if (present(std_dev)) then
      if (.not. std_ok(std_dev, 'std_dev', err)) return
      call finish(c_jet_u(jet_u64(mk_in(image, n), mk_in(std_dev, size(std_dev)), sh, mk_in(kernel, size(kernel)), ks, &
                           mk_out(o), mk_out(e), mk_out(s)), d), d, err)
      if (err%kind == 0) then
        out = o%d(1:n); out_std_dev = e%d(1:n)
      end if
    else
      call finish(c_jet(jet64(mk_in(image, n), sh, mk_in(kernel, size(kernel)), ks, mk_out(o), mk_out(s)), d), d, err)
      if (err%kind == 0) out = o%d(1:n)
    end if
  end subroutine hs_jet_image_filter

  ! ---- compound Poisson ----
  subroutine hs_compound_poisson(mean, single, n, out, err, std_dev, std_mean, out_std_dev)
    real(c_double), intent(in) :: mean
    real(c_double), contiguous, target, intent(in) :: single(:)
    integer, intent(in) :: n
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:)
    real(c_double), intent(in), optional :: std_mean
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    type(obuf), target :: o, e, s
    type(detail_c) :: d
    integer(c_size_t) :: sl
    real(c_double) :: sm
    allocate(out(0))
    if (n < 0) then
      call fail(err, HS_INVALID, 'n', 'must not be negative'); return
    end if
    if (.not. pair_ok(present(std_dev), present(out_std_dev), err)) return
    if (present(out_std_dev)) allocate(out_std_dev(0))
    if (present(std_mean) .and. .not. present(std_dev)) then
      call fail(err, HS_INVALID, 'std_dev', 'is needed when std_mean is given'); return
    end if
    call hs_compound_poisson_scratch_len(n, size(single), sl, err)
    if (err%kind /= 0) return
    call ob_init(o, n); call ob_init(e, n); call ob_init(s, int(sl))
    if (present(std_dev)) then
      if (.not. std_ok(std_dev, 'std_dev', err)) return
      sm = 0.0_c_double
      if (present(std_mean)) sm = std_mean
      call finish(c_cp_u(cp_u64(mean, mk_in(single, size(single)), sm, mk_in(std_dev, size(std_dev)), &
                          mk_out(o), mk_out(e), mk_out(s)), d), d, err)
      if (err%kind == 0) then
        out = o%d(1:n); out_std_dev = e%d(1:n)
      end if
    else
      call finish(c_cp(cp64(mean, mk_in(single, size(single)), mk_out(o), mk_out(s)), d), d, err)
      if (err%kind == 0) out = o%d(1:n)
    end if
  end subroutine hs_compound_poisson

  subroutine hs_compound_poisson_panjer(mean, single, n, out, err)
    real(c_double), intent(in) :: mean
    real(c_double), contiguous, target, intent(in) :: single(:)
    integer, intent(in) :: n
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    type(obuf), target :: o
    type(detail_c) :: d
    allocate(out(0))
    if (n < 0) then
      call fail(err, HS_INVALID, 'n', 'must not be negative'); return
    end if
    call ob_init(o, n)
    call finish(c_cp_panjer(cp_panjer64(mean, mk_in(single, size(single)), mk_out(o)), d), d, err)
    if (err%kind == 0) out = o%d(1:n)
  end subroutine hs_compound_poisson_panjer

  ! ---- Wiener deconvolution ----
  subroutine hs_wiener_deconvolve(data, response, noise_power, signal_power, out, err, std_dev, out_std_dev)
    real(c_double), contiguous, target, intent(in) :: data(:), response(:), noise_power(:), signal_power(:)
    real(c_double), allocatable, intent(out) :: out(:)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:)
    real(c_double), allocatable, intent(out), optional :: out_std_dev(:)
    type(obuf), target :: o, e, s
    type(detail_c) :: d
    integer :: n
    n = size(data)
    allocate(out(0))
    if (.not. pair_ok(present(std_dev), present(out_std_dev), err)) return
    if (present(out_std_dev)) allocate(out_std_dev(0))
    call ob_init(o, n); call ob_init(e, n); call ob_init(s, 6 * n)
    if (present(std_dev)) then
      if (.not. std_ok(std_dev, 'std_dev', err)) return
      call finish(c_wiener_u(wiener_u64(mk_in(data, n), mk_in(response, size(response)), &
                             mk_in(noise_power, size(noise_power)), mk_in(signal_power, size(signal_power)), &
                             mk_in(std_dev, size(std_dev)), mk_out(o), mk_out(e), mk_out(s)), d), d, err)
      if (err%kind == 0) then
        out = o%d(1:n); out_std_dev = e%d(1:n)
      end if
    else
      call finish(c_wiener(wiener64(mk_in(data, n), mk_in(response, size(response)), &
                           mk_in(noise_power, size(noise_power)), mk_in(signal_power, size(signal_power)), &
                           mk_out(o), mk_out(s)), d), d, err)
      if (err%kind == 0) out = o%d(1:n)
    end if
  end subroutine hs_wiener_deconvolve

  ! ---- optimal filter ----
  ! covariance is the flat, row after row, n by n matrix. variances(1) is the amplitude, variances(2) the time.
  subroutine hs_optimal_filter(pulse, slope, covariance, amplitude_weights, time_weights, variances, err)
    real(c_double), contiguous, target, intent(in) :: pulse(:), slope(:), covariance(:)
    real(c_double), allocatable, intent(out) :: amplitude_weights(:), time_weights(:)
    real(c_double), intent(out) :: variances(2)
    type(hs_error), intent(out) :: err
    type(obuf), target :: a, t, w
    type(pair64), target :: v
    type(detail_c) :: d
    integer :: n
    n = size(pulse)
    allocate(amplitude_weights(0), time_weights(0))
    variances = 0.0_c_double
    v = pair64(0.0_c_double, 0.0_c_double)
    call ob_init(a, n); call ob_init(t, n)
    call ob_init(w, n * n + 2 * n)
    call finish(c_optimal(optimal64(mk_in(pulse, n), mk_in(slope, size(slope)), mk_in(covariance, size(covariance)), &
                          mk_out(a), mk_out(t), mk_out(w), c_loc(v)), d), d, err)
    if (err%kind == 0) then
      amplitude_weights = a%d(1:n); time_weights = t%d(1:n)
      variances = [v%first, v%second]
    end if
  end subroutine hs_optimal_filter

  ! result(1:2) is the amplitude and the time. With std_dev, result_std(1:2) is their uncertainty.
  subroutine hs_apply_filter(samples, amplitude_weights, time_weights, result, err, std_dev, result_std)
    real(c_double), contiguous, target, intent(in) :: samples(:), amplitude_weights(:), time_weights(:)
    real(c_double), intent(out) :: result(2)
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:)
    real(c_double), intent(out), optional :: result_std(2)
    type(pair64), target :: p
    type(quad64), target :: q
    type(detail_c) :: d
    result = 0.0_c_double
    if (present(result_std)) result_std = 0.0_c_double
    p = pair64(0.0_c_double, 0.0_c_double)
    q = quad64(p, p)
    if (present(std_dev)) then
      if (.not. present(result_std)) then
        call fail(err, HS_INVALID, 'result_std', 'is needed when std_dev is given'); return
      end if
      if (.not. std_ok(std_dev, 'std_dev', err)) return
      call finish(c_apply_u(apply_u64(mk_in(samples, size(samples)), mk_in(amplitude_weights, size(amplitude_weights)), &
                           mk_in(time_weights, size(time_weights)), mk_in(std_dev, size(std_dev)), c_loc(q)), d), d, err)
      if (err%kind == 0) then
        result = [q%value%first, q%value%second]
        result_std = [q%std_dev%first, q%std_dev%second]
      end if
    else
      call finish(c_apply(apply64(mk_in(samples, size(samples)), mk_in(amplitude_weights, size(amplitude_weights)), &
                         mk_in(time_weights, size(time_weights)), c_loc(p)), d), d, err)
      if (err%kind == 0) result = [p%first, p%second]
    end if
  end subroutine hs_apply_filter

  ! ---- beam tune ----
  subroutine hs_beam_tune(turns, tune, err, std_dev, tune_std)
    real(c_double), contiguous, target, intent(in) :: turns(:)
    real(c_double), intent(out) :: tune
    type(hs_error), intent(out) :: err
    real(c_double), contiguous, target, intent(in), optional :: std_dev(:)
    real(c_double), intent(out), optional :: tune_std
    type(obuf), target :: w
    real(c_double), target :: v
    type(pair64), target :: p
    type(detail_c) :: d
    tune = 0.0_c_double
    if (present(tune_std)) tune_std = 0.0_c_double
    v = 0.0_c_double
    p = pair64(0.0_c_double, 0.0_c_double)
    call ob_init(w, size(turns))
    if (present(std_dev)) then
      if (.not. present(tune_std)) then
        call fail(err, HS_INVALID, 'tune_std', 'is needed when std_dev is given'); return
      end if
      if (.not. std_ok(std_dev, 'std_dev', err)) return
      call finish(c_beam_u(beam_u64(mk_in(turns, size(turns)), mk_in(std_dev, size(std_dev)), mk_out(w), c_loc(p)), d), &
                  d, err)
      if (err%kind == 0) then
        tune = p%first; tune_std = p%second
      end if
    else
      call finish(c_beam(beam64(mk_in(turns, size(turns)), mk_out(w), c_loc(v)), d), d, err)
      if (err%kind == 0) tune = v
    end if
  end subroutine hs_beam_tune

  ! ---- callbacks into Fortran ----
  function phi_cb(t, ctx) bind(c) result(p)
    real(c_double), value :: t
    type(c_ptr), value :: ctx
    type(pair64) :: p
    complex(c_double) :: z
    z = active_phi(t)
    p%first = real(z, c_double)
    p%second = aimag(z)
    if (.false.) p%first = p%first + merge(0.0_c_double, 0.0_c_double, c_associated(ctx))
  end function phi_cb

  function f_cb(b, ctx) bind(c) result(r)
    real(c_double), value :: b
    type(c_ptr), value :: ctx
    real(c_double) :: r
    r = active_f(b)
    if (.false.) r = r + merge(0.0_c_double, 0.0_c_double, c_associated(ctx))
  end function f_cb

  subroutine inversion_any(cdf, phi, x, limits, value, error, err)
    logical, intent(in) :: cdf
    procedure(hs_phi) :: phi
    real(c_double), intent(in) :: x
    type(hs_limits), intent(in) :: limits
    real(c_double), intent(out) :: value, error
    type(hs_error), intent(out) :: err
    type(pair64), target :: p
    type(inversion64) :: a
    type(detail_c) :: d
    value = 0.0_c_double; error = 0.0_c_double
    if (limits%max_panels < 0) then
      call fail(err, HS_INVALID, 'limits', 'max_panels must not be negative'); return
    end if
    p = pair64(0.0_c_double, 0.0_c_double)
    active_phi => phi
    a = inversion64(c_funloc(phi_cb), c_null_ptr, x, &
                    limits64(limits%tolerance, limits%t_max, int(limits%max_panels, c_size_t)), c_loc(p))
    if (cdf) then
      call finish(c_distribution_at(a, d), d, err)
    else
      call finish(c_density_at(a, d), d, err)
    end if
    active_phi => null()
    if (err%kind == 0) then
      value = p%first; error = p%second
    end if
  end subroutine inversion_any

  subroutine hs_density_at(phi, x, limits, value, error, err)
    procedure(hs_phi) :: phi
    real(c_double), intent(in) :: x
    type(hs_limits), intent(in) :: limits
    real(c_double), intent(out) :: value, error
    type(hs_error), intent(out) :: err
    call inversion_any(.false., phi, x, limits, value, error, err)
  end subroutine hs_density_at

  subroutine hs_distribution_at(phi, x, limits, value, error, err)
    procedure(hs_phi) :: phi
    real(c_double), intent(in) :: x
    type(hs_limits), intent(in) :: limits
    real(c_double), intent(out) :: value, error
    type(hs_error), intent(out) :: err
    call inversion_any(.true., phi, x, limits, value, error, err)
  end subroutine hs_distribution_at

  subroutine hs_transverse_momentum(f, q, step, terms, value, error, err)
    procedure(hs_integrand) :: f
    real(c_double), intent(in) :: q, step
    integer, intent(in) :: terms
    real(c_double), intent(out) :: value, error
    type(hs_error), intent(out) :: err
    type(pair64), target :: p
    type(detail_c) :: d
    value = 0.0_c_double; error = 0.0_c_double
    if (terms < 0) then
      call fail(err, HS_INVALID, 'terms', 'must not be negative'); return
    end if
    p = pair64(0.0_c_double, 0.0_c_double)
    active_f => f
    call finish(c_transverse(transverse64(c_funloc(f_cb), c_null_ptr, q, step, int(terms, c_size_t), c_loc(p)), d), d, err)
    active_f => null()
    if (err%kind == 0) then
      value = p%first; error = p%second
    end if
  end subroutine hs_transverse_momentum

end module hepspectral
