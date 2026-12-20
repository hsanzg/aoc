program d11
  use, intrinsic :: iso_fortran_env, only : int64
  implicit none

  ! A treap of disjoint intervals [a, b].
  type :: treap
    integer(int64) :: a, b
    real :: p
    type(treap), pointer :: l => null(), r => null()
  end type treap

  type :: inst
    character :: op = '+', con = ' '
    integer(int64) :: im = 0, thr = 0
  end type inst

  abstract interface
    subroutine inst_cb(in)
      import :: inst
      type(inst), intent(in) :: in
    end subroutine
  end interface

  integer(int64) :: a = 2026
  type(inst), allocatable :: ins(:)
  type(treap), pointer :: t
  integer :: i

  allocate(t, source=treap(a, a, 0.5))

  call read()
  do i = 1, size(ins)
    call fwd(ins(i))
  end do
  write (*, *) a
  do i = size(ins), 1, -1
    call back(ins(i))
  end do
  write (*, *) card(t)
contains
  subroutine read()
    character(len=128) :: l
    integer :: s

    allocate(ins(0))
    do
      read (*, '(a)', iostat=s) l
      if (s /= 0) exit
      if (l(1:1) == 'a') ins = [ins, parse(l)]
    end do
  end subroutine read

  function parse(l) result(in)
    character(len=*), intent(in) :: l
    type(inst) :: in
    integer :: i

    if (l(7:7) == 'a') then ! acc = acc + im
      read (l(13:), *) in%im
    else ! acc = im - acc
      in%op = '-'
      read (l(7:), *) in%im
    end if
    i = index(l, 'if')
    if (i > 0) then ! if acc con thr
      in%con = l(i+7:i+7)
      read (l(i+9:), *) in%thr
    end if
  end function parse

  subroutine fwd(in)
    type(inst), intent(in) :: in

    if (in%con == '<' .and. a >= in%thr) return
    if (in%con == '>' .and. a <= in%thr) return
    if (in%op == '+') then
      a = a + in%im
    else
      a = in%im - a
    end if
  end subroutine fwd

  subroutine back(in)
    type(inst), intent(in) :: in
    type(treap), pointer :: s
    integer(int64), parameter :: inf = huge(0_int64)

    s => null() ! the "survivors".
    if (in%con == '>') s => copy(t, -inf, in%thr)
    if (in%con == '<') s => copy(t, in%thr, inf)
    call apply(t, in%op, in%im)
    if (in%con == '>') t => join(s, keep_ge(t, in%thr + 1))
    if (in%con == '<') t => join(keep_le(t, in%thr - 1), s)
  end subroutine back

  recursive function card(t) result(n)
    type(treap), pointer, intent(in) :: t
    integer(int64) :: n

    n = 0
    if (associated(t)) n = t%b - t%a + 1 + card(t%l) + card(t%r)
  end function card

  function leftmost(t) result(l)
    type(treap), pointer, intent(in) :: t
    type(treap), pointer :: l

    l => t
    do while (associated(l%l))
      l => l%l
    end do
  end function leftmost

  function rightmost(t) result(r)
    type(treap), pointer, intent(in) :: t
    type(treap), pointer :: r

    r => t
    do while (associated(r%r))
      r => r%r
    end do
  end function rightmost

  ! Partition t into l, r depending on whether a <= x.
  recursive subroutine split(t, x, l, r)
    type(treap), pointer, intent(in) :: t
    integer(int64), intent(in) :: x
    type(treap), pointer, intent(out) :: l, r
    type(treap), pointer :: c

    if (.not. associated(t)) then
      nullify(l, r)
    else if (t%a <= x) then
      c => t%r; l => t
      call split(c, x, t%r, r)
    else
      c => t%l; r => t
      call split(c, x, l, t%l)
    end if
  end subroutine split

  recursive function merge(l, r) result(m)
    type(treap), pointer, intent(in) :: l, r
    type(treap), pointer :: m

    if (.not. associated(l)) then
      m => r
    else if (.not. associated(r)) then
      m => l
    else if (l%p < r%p) then
      r%l => merge(l, r%l); m => r
    else
      l%r => merge(l%r, r); m => l
    end if
  end function merge

  recursive subroutine drop(t)
    type(treap), pointer, intent(inout) :: t

    if (.not. associated(t)) return
    call drop(t%l); call drop(t%r)
    deallocate(t)
  end subroutine drop

  function join(l, r) result(m)
    type(treap), pointer, intent(in) :: l, r
    type(treap), pointer :: m, p, q, c

    c => r
    if (associated(l) .and. associated(r)) then
      p => rightmost(l)
      q => leftmost(c)
      if (p%b + 1 == q%a) then
        p%b = q%b
        call split(r, q%a, q, c)
        call drop(q)
      end if
    end if
    m => merge(l, c)
  end function join

  function keep_le(t, x) result(l)
    type(treap), pointer, intent(in) :: t
    integer(int64), intent(in) :: x
    type(treap), pointer :: l, r, p

    call split(t, x, l, r)
    call drop(r)
    if (associated(l)) then
      p => rightmost(l)
      if (p%b > x) p%b = x
    end if
  end function keep_le

  function keep_ge(t, x) result(r)
    type(treap), pointer, intent(in) :: t
    integer(int64), intent(in) :: x
    type(treap), pointer :: l, r, p, c

    call split(t, x - 1, l, r)
    if (associated(l)) then
      p => rightmost(l)
      if (p%b >= x) then
        c => l
        call split(c, p%a - 1, l, p)
        p%a = x
        r => merge(p, r)
      end if
    end if
    call drop(l)
  end function keep_ge

  recursive subroutine heapify(t)
    type(treap), pointer, intent(in) :: t
    type(treap), pointer :: m
    real :: p

    m => t
    if (associated(t%l)) then
      if (t%l%p > m%p) m => t%l
    end if
    if (associated(t%r)) then
      if (t%r%p > m%p) m => t%r
    end if
    if (associated(m, t)) return
    p = t%p; t%p = m%p; m%p = p
    call heapify(m)
  end subroutine heapify

  recursive function copy(t, u, v) result(c)
    type(treap), pointer, intent(in) :: t
    integer(int64), intent(in) :: u, v
    type(treap), pointer :: c

    c => null()
    if (.not. associated(t)) return
    if (t%b < u) then
      c => copy(t%r, u, v)
    else if (v < t%a) then
      c => copy(t%l, u, v)
    else
      allocate(c)
      c%a = max(t%a, u); c%b = min(t%b, v)
      call random_number(c%p)
      c%l => copy(t%l, u, v); c%r => copy(t%r, u, v)
      call heapify(c)
    end if
  end function copy

  recursive subroutine apply(t, op, im)
    type(treap), pointer, intent(in) :: t
    character, intent(in) :: op
    integer(int64), intent(in) :: im
    integer(int64) :: a
    type(treap), pointer :: l

    if (.not. associated(t)) return
    if (op == '+') then
      t%a = t%a - im; t%b = t%b - im
    else
      a = t%a; t%a = im - t%b; t%b = im - a
      l => t%l; t%l => t%r; t%r => l
    end if
    call apply(t%l, op, im)
    call apply(t%r, op, im)
  end subroutine apply
end program d11
