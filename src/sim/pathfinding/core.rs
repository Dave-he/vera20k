/
/
!
 
A
*
 
p
a
t
h
f
i
n
d
i
n
g
 
o
n
 
t
h
e
 
i
s
o
m
e
t
r
i
c
 
g
r
i
d
.
/
/
!
/
/
!
 
P
a
t
h
G
r
i
d
 
s
t
o
r
e
s
 
p
e
r
-
c
e
l
l
 
w
a
l
k
a
b
i
l
i
t
y
 
a
n
d
 
b
r
i
d
g
e
 
m
e
t
a
d
a
t
a
 
(
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
,
/
/
!
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
,
 
t
r
a
n
s
i
t
i
o
n
,
 
h
e
i
g
h
t
 
l
e
v
e
l
s
)
.
 
A
*
 
r
e
a
d
s
 
i
t
s
 
h
e
i
g
h
t
s
 
a
n
d
 
b
r
i
d
g
e
/
/
!
 
f
l
a
g
s
 
f
o
r
 
n
o
d
e
 
h
e
i
g
h
t
s
 
a
n
d
 
c
l
o
s
e
d
 
l
i
s
t
s
.
/
/
!
/
/
!
 
E
v
e
r
y
 
s
e
a
r
c
h
 
a
s
k
s
 
t
h
e
 
F
o
o
t
'
s
 
U
n
i
t
/
I
n
f
a
n
t
r
y
 
`
+
0
x
1
A
C
`
 
r
e
c
e
i
v
e
r
 
f
o
r
 
e
a
c
h
/
/
!
 
n
e
i
g
h
b
o
r
;
 
i
t
s
 
n
a
t
i
v
e
 
c
o
s
t
 
c
l
a
s
s
 
d
r
i
v
e
s
 
e
x
p
a
n
s
i
o
n
 
a
n
d
 
e
d
g
e
 
c
o
s
t
 
h
e
r
e
.
 
T
h
e
/
/
!
 
s
a
m
e
 
a
d
m
i
t
t
e
d
 
s
e
a
r
c
h
 
o
w
n
s
 
i
t
s
 
t
e
m
p
o
r
a
r
y
 
m
a
r
k
e
r
s
 
t
h
r
o
u
g
h
 
r
e
c
o
n
s
t
r
u
c
t
i
o
n
 
a
n
d
/
/
!
 
b
o
t
h
 
f
i
n
i
s
h
i
n
g
 
p
a
s
s
e
s
.
/
/
!
/
/
!
 
#
#
 
D
e
p
e
n
d
e
n
c
y
 
r
u
l
e
s
/
/
!
 
-
 
P
a
r
t
 
o
f
 
s
i
m
/
 
—
 
d
e
p
e
n
d
s
 
o
n
 
m
a
p
/
 
(
r
e
s
o
l
v
e
d
 
t
e
r
r
a
i
n
 
f
o
r
 
w
a
l
k
a
b
i
l
i
t
y
)
.
/
/
!
 
-
 
s
i
m
/
 
N
E
V
E
R
 
d
e
p
e
n
d
s
 
o
n
 
r
e
n
d
e
r
/
,
 
u
i
/
,
 
a
u
d
i
o
/
,
 
n
e
t
/
.
use super::goal_field::GoalField;
u
s
e
 
s
u
p
e
r
:
:
s
e
a
r
c
h
_
t
a
b
l
e
:
:
S
e
a
r
c
h
T
a
b
l
e
;
u
s
e
 
s
u
p
e
r
:
:
z
o
n
e
_
h
i
e
r
a
r
c
h
y
:
:
{
M
a
r
k
e
d
Z
o
n
e
s
,
 
Z
o
n
e
L
e
v
e
l
G
r
a
p
h
}
;
u
s
e
 
s
u
p
e
r
:
:
z
o
n
e
_
m
a
p
:
:
Z
o
n
e
I
d
;
u
s
e
 
s
u
p
e
r
:
:
z
o
n
e
_
s
e
a
r
c
h
:
:
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
;
u
s
e
 
c
r
a
t
e
:
:
m
a
p
:
:
b
r
i
d
g
e
_
f
a
c
t
s
:
:
B
R
I
D
G
E
_
F
L
A
G
_
A
N
C
H
O
R
_
S
E
L
F
;
u
s
e
 
c
r
a
t
e
:
:
m
a
p
:
:
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
:
:
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
;
u
s
e
 
c
r
a
t
e
:
:
m
a
p
:
:
t
u
b
e
_
f
a
c
t
s
:
:
T
u
b
e
I
d
;
u
s
e
 
c
r
a
t
e
:
:
r
u
l
e
s
:
:
t
e
r
r
a
i
n
_
r
u
l
e
s
:
:
L
a
n
d
T
y
p
e
;
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
m
o
v
e
m
e
n
t
:
:
l
o
c
o
m
o
t
o
r
:
:
M
o
v
e
m
e
n
t
L
a
y
e
r
;
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
o
v
e
r
l
a
y
_
g
r
i
d
:
:
O
v
e
r
l
a
y
G
r
i
d
;
u
s
e
 
c
r
a
t
e
:
:
u
t
i
l
:
:
d
i
r
e
c
t
i
o
n
:
:
D
I
R
E
C
T
I
O
N
_
D
E
L
T
A
S
;
u
s
e
 
c
r
a
t
e
:
:
u
t
i
l
:
:
n
a
t
i
v
e
_
x
8
7
:
:
{
    NativeF32Bits, NativeF64Bits, X87Chop53, X87Ordering, chop_sum_f32, sqrt_approx_f32,
}
;
u
s
e
 
s
t
d
:
:
c
e
l
l
:
:
{
C
e
l
l
,
 
R
e
f
C
e
l
l
}
;
/
/
/
 
A
c
c
e
p
t
e
d
 
n
a
t
i
v
e
 
p
a
t
h
 
d
e
s
c
r
i
p
t
o
r
 
(
`
g
a
m
e
m
d
.
e
x
e
 
4
2
A
A
9
0
`
 
r
e
a
d
s
 
t
h
e
 
p
a
r
e
n
t
 
d
e
s
c
r
i
p
t
o
r
'
s
/
/
/
 
h
e
i
g
h
t
 
i
n
t
o
 
e
a
c
h
 
o
u
t
g
o
i
n
g
-
h
e
i
g
h
t
 
s
l
o
t
)
.
 
T
h
e
 
s
e
l
e
c
t
e
d
 
c
e
l
l
/
l
i
s
t
 
i
s
 
s
t
a
m
p
e
d
/
/
/
 
c
l
o
s
e
d
 
a
t
 
g
e
n
e
r
a
t
i
o
n
,
 
s
o
 
t
h
i
s
 
p
a
r
e
n
t
 
a
n
d
 
h
e
i
g
h
t
 
a
r
e
 
w
r
i
t
t
e
n
 
t
o
g
e
t
h
e
r
 
o
n
c
e
/
/
/
 
a
n
d
 
c
a
n
n
o
t
 
b
e
 
r
e
p
l
a
c
e
d
 
w
h
i
l
e
 
a
 
d
e
s
c
e
n
d
a
n
t
 
s
t
i
l
l
 
p
o
i
n
t
s
 
a
t
 
t
h
e
m
.
 
N
a
t
i
v
e
 
e
x
e
c
u
t
i
o
n
:
/
/
/
 
`
t
o
o
l
s
/
s
p
a
t
i
a
l
_
o
r
a
c
l
e
/
a
s
t
a
r
_
p
a
t
h
_
f
i
n
i
s
h
i
n
g
.
{
p
y
,
j
s
o
n
}
`
 
(
s
u
p
p
l
i
e
d
 
c
h
a
i
n
s
)
.
#
[
d
e
r
i
v
e
(
C
l
o
n
e
,
 
C
o
p
y
)
]
s
t
r
u
c
t
 
P
a
t
h
D
e
s
c
r
i
p
t
o
r
 
{
 
 
 
 
/
/
/
 
T
h
e
 
p
a
r
e
n
t
'
s
 
c
e
l
l
 
i
n
d
e
x
 
a
n
d
 
l
i
s
t
 
(
[
`
e
n
c
o
d
e
_
f
r
o
m
`
]
)
,
 
`
u
3
2
:
:
M
A
X
`
 
f
o
r
 
t
h
e
 
 
 
 
/
/
/
 
s
t
a
r
t
.
 
 
 
 
p
a
r
e
n
t
:
 
u
3
2
,
 
 
 
 
h
e
i
g
h
t
:
 
i
1
6
,
 
 
 
 
/
/
/
 
T
h
e
 
g
 
i
t
s
 
n
o
d
e
 
w
a
s
 
c
r
e
a
t
e
d
 
w
i
t
h
,
 
w
h
i
c
h
 
t
h
e
 
m
a
i
n
 
l
o
o
p
 
a
l
s
o
 
k
e
e
p
s
 
p
e
r
 
 
 
 
/
/
/
 
l
i
s
t
 
(
`
+
0
x
2
4
`
 
g
r
o
u
n
d
,
 
`
+
0
x
2
0
`
 
d
e
c
k
;
 
w
r
i
t
t
e
n
 
a
t
 
`
0
x
0
0
4
2
A
1
2
5
.
.
0
x
0
0
4
2
A
1
5
6
`
)
 
 
 
 
/
/
/
 
f
o
r
 
i
t
s
 
c
l
o
s
e
d
-
c
a
n
d
i
d
a
t
e
 
t
e
s
t
 
(
[
`
c
l
o
s
e
d
_
c
a
n
d
i
d
a
t
e
_
r
e
t
r
i
e
d
`
]
)
.
 
 
 
 
g
:
 
f
3
2
,
}
i
m
p
l
 
P
a
t
h
D
e
s
c
r
i
p
t
o
r
 
{
 
 
 
 
c
o
n
s
t
 
U
N
V
I
S
I
T
E
D
:
 
S
e
l
f
 
=
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
p
a
r
e
n
t
:
 
u
3
2
:
:
M
A
X
,
 
 
 
 
 
 
 
 
h
e
i
g
h
t
:
 
0
,
 
 
 
 
 
 
 
 
g
:
 
0
.
0
,
 
 
 
 
}
;
}
/
/
/
 
O
n
e
 
l
a
y
e
r
'
s
 
c
l
o
s
e
d
 
l
i
s
t
:
 
a
 
(
c
e
l
l
,
 
l
a
y
e
r
)
 
i
s
 
c
l
o
s
e
d
 
i
n
 
t
h
e
 
r
u
n
n
i
n
g
 
s
e
a
r
c
h
/
/
/
 
w
h
i
l
e
 
i
t
 
h
o
l
d
s
 
a
 
d
e
s
c
r
i
p
t
o
r
.
 
C
l
o
s
i
n
g
 
w
r
i
t
e
s
 
t
h
e
 
d
e
s
c
r
i
p
t
o
r
/
/
/
 
(
c
l
o
s
e
-
o
n
-
g
e
n
e
r
a
t
i
o
n
)
,
 
s
o
 
a
 
c
l
o
s
e
d
 
c
e
l
l
'
s
 
p
a
r
e
n
t
 
a
n
d
 
h
e
i
g
h
t
 
a
r
e
 
c
u
r
r
e
n
t
.
t
y
p
e
 
C
l
o
s
e
d
L
a
y
e
r
 
=
 
S
e
a
r
c
h
T
a
b
l
e
<
P
a
t
h
D
e
s
c
r
i
p
t
o
r
>
;
/
/
/
 
T
h
e
 
o
p
e
n
 
l
i
s
t
,
 
u
n
b
o
u
n
d
e
d
.
 
R
e
s
i
d
u
a
l
:
 
`
A
S
t
a
r
_
c
r
e
a
t
e
_
n
o
d
e
`
 
t
a
k
e
s
 
e
a
c
h
 
n
o
d
e
/
/
/
 
f
r
o
m
 
a
 
p
o
o
l
 
o
f
 
6
5
,
5
3
6
 
(
`
P
a
t
h
f
i
n
d
e
r
C
l
a
s
s
+
0
x
1
0
`
,
 
a
l
l
o
c
a
t
e
d
 
a
t
 
`
0
x
0
0
4
2
A
7
E
0
`
)
/
/
/
 
w
i
t
h
 
n
o
 
b
o
u
n
d
 
c
h
e
c
k
 
(
`
0
x
0
0
4
2
A
4
6
6
.
.
0
x
0
0
4
2
A
4
7
9
`
)
,
 
s
o
 
g
a
m
e
m
d
'
s
 
6
5
,
5
3
7
t
h
 
n
o
d
e
/
/
/
 
l
a
n
d
s
 
o
n
 
t
h
e
 
p
o
o
l
'
s
 
c
o
u
n
t
 
a
n
d
 
t
h
e
 
s
e
a
r
c
h
 
c
o
r
r
u
p
t
s
 
m
e
m
o
r
y
 
f
r
o
m
 
t
h
e
r
e
 
o
n
.
/
/
/
 
T
h
e
 
o
p
e
n
 
l
i
s
t
'
s
 
n
a
t
i
v
e
 
s
i
z
e
,
 
`
0
x
1
0
0
0
0
`
 
(
`
0
x
0
0
4
2
A
7
6
0
`
)
,
 
c
a
n
 
o
n
l
y
 
b
i
n
d
 
a
f
t
e
r
/
/
/
 
t
h
a
t
.
 
V
E
R
A
 
c
r
e
a
t
e
s
 
n
o
d
e
s
 
o
n
 
d
e
m
a
n
d
 
a
n
d
 
b
o
u
n
d
s
 
n
e
i
t
h
e
r
.
 
T
r
i
g
g
e
r
:
 
a
 
s
e
a
r
c
h
/
/
/
 
c
r
e
a
t
i
n
g
 
m
o
r
e
 
t
h
a
n
 
6
5
,
5
3
6
 
n
o
d
e
s
,
 
o
n
e
 
p
e
r
 
r
e
a
c
h
e
d
 
c
e
l
l
 
a
n
d
 
l
a
y
e
r
.
 
E
f
f
e
c
t
:
/
/
/
 
t
h
e
 
s
e
a
r
c
h
 
g
o
e
s
 
o
n
 
w
h
e
r
e
 
g
a
m
e
m
d
'
s
 
c
o
r
r
u
p
t
s
 
m
e
m
o
r
y
.
 
F
r
e
q
u
e
n
c
y
:
 
s
e
a
r
c
h
e
s
/
/
/
 
r
e
a
c
h
i
n
g
 
m
o
r
e
 
t
h
a
n
 
a
b
o
u
t
 
6
5
,
0
0
0
 
c
e
l
l
s
,
 
s
u
c
h
 
a
s
 
l
o
n
g
 
r
o
u
t
e
s
 
o
n
 
t
h
e
 
5
0
0
x
5
0
0
/
/
/
 
s
c
a
l
e
 
m
a
p
 
(
a
b
o
u
t
 
1
2
5
,
0
0
0
 
c
e
l
l
s
)
.
 
D
o
w
n
s
t
r
e
a
m
 
r
i
s
k
:
 
n
o
n
e
 
w
i
t
h
i
n
 
V
E
R
A
.
t
y
p
e
 
O
p
e
n
L
i
s
t
 
=
 
c
r
a
t
e
:
:
u
t
i
l
:
:
n
a
t
i
v
e
_
h
e
a
p
:
:
N
a
t
i
v
e
H
e
a
p
<
A
S
t
a
r
N
o
d
e
>
;
c
o
n
s
t
 
O
P
E
N
_
L
I
S
T
_
S
I
Z
E
:
 
u
s
i
z
e
 
=
 
u
s
i
z
e
:
:
M
A
X
;
/
/
/
 
R
e
u
s
a
b
l
e
 
s
c
r
a
t
c
h
 
f
o
r
 
`
a
s
t
a
r
_
s
e
a
r
c
h
`
.
 
L
i
v
e
s
 
i
n
 
a
 
t
h
r
e
a
d
-
l
o
c
a
l
 
s
o
 
r
e
p
e
a
t
e
d
/
/
/
 
r
e
p
a
t
h
s
 
s
h
a
r
e
 
o
n
e
 
s
e
t
 
o
f
 
f
u
l
l
-
m
a
p
-
s
i
z
e
d
 
b
u
f
f
e
r
s
 
i
n
s
t
e
a
d
 
o
f
 
a
l
l
o
c
a
t
i
n
g
 
t
h
e
m
/
/
/
 
p
e
r
 
c
a
l
l
 
(
w
a
s
 
t
h
e
 
d
o
m
i
n
a
n
t
 
h
e
a
p
 
p
r
e
s
s
u
r
e
 
s
o
u
r
c
e
 
d
u
r
i
n
g
 
r
e
p
a
t
h
 
s
t
o
r
m
s
 
—
/
/
/
 
e
n
g
i
n
e
e
r
 
m
i
c
r
o
,
 
s
c
a
t
t
e
r
 
c
a
s
c
a
d
e
s
)
.
/
/
/
/
/
/
 
A
 
s
e
a
r
c
h
 
t
o
u
c
h
e
s
 
o
n
l
y
 
t
h
e
 
c
e
l
l
s
 
i
t
 
r
e
a
c
h
e
s
,
 
s
o
 
`
r
e
s
e
t
`
 
c
l
e
a
r
s
 
o
n
l
y
 
t
h
e
/
/
/
 
c
l
o
s
e
d
 
l
i
s
t
s
'
 
o
n
e
 
b
i
t
 
p
e
r
 
c
e
l
l
,
 
n
o
t
 
t
h
e
i
r
 
e
n
t
r
i
e
s
 
(
s
e
e
 
`
S
e
a
r
c
h
T
a
b
l
e
`
)
.
 
T
h
e
/
/
/
 
b
u
f
f
e
r
s
 
g
r
o
w
 
w
h
e
n
 
a
 
m
a
p
 
i
s
 
b
i
g
g
e
r
 
t
h
a
n
 
a
n
y
 
b
e
f
o
r
e
;
 
t
h
e
 
o
p
e
n
 
l
i
s
t
 
i
s
/
/
/
 
c
l
e
a
r
e
d
 
b
u
t
 
k
e
e
p
s
 
c
a
p
a
c
i
t
y
.
 
U
s
e
 
t
h
r
o
u
g
h
 
`
w
i
t
h
_
p
a
t
h
f
i
n
d
_
w
o
r
k
s
p
a
c
e
`
 
o
n
l
y
;
 
i
t
/
/
/
 
a
s
s
e
r
t
s
 
n
o
n
-
r
e
e
n
t
r
a
n
c
y
 
s
o
 
a
 
f
u
t
u
r
e
 
r
e
c
u
r
s
i
v
e
 
A
*
 
c
a
l
l
e
r
 
f
a
i
l
s
 
l
o
u
d
l
y
 
i
n
s
t
e
a
d
/
/
/
 
o
f
 
s
i
l
e
n
t
l
y
 
s
h
a
r
i
n
g
 
b
u
f
f
e
r
s
.
s
t
r
u
c
t
 
P
a
t
h
f
i
n
d
W
o
r
k
s
p
a
c
e
 
{
 
 
 
 
g
r
o
u
n
d
:
 
C
l
o
s
e
d
L
a
y
e
r
,
 
 
 
 
b
r
i
d
g
e
:
 
C
l
o
s
e
d
L
a
y
e
r
,
 
 
 
 
o
p
e
n
:
 
O
p
e
n
L
i
s
t
,
}
i
m
p
l
 
D
e
f
a
u
l
t
 
f
o
r
 
P
a
t
h
f
i
n
d
W
o
r
k
s
p
a
c
e
 
{
 
 
 
 
f
n
 
d
e
f
a
u
l
t
(
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
:
 
C
l
o
s
e
d
L
a
y
e
r
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
:
 
C
l
o
s
e
d
L
a
y
e
r
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
o
p
e
n
:
 
O
p
e
n
L
i
s
t
:
:
n
e
w
(
O
P
E
N
_
L
I
S
T
_
S
I
Z
E
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
i
m
p
l
 
P
a
t
h
f
i
n
d
W
o
r
k
s
p
a
c
e
 
{
 
 
 
 
f
n
 
r
e
s
e
t
(
&
m
u
t
 
s
e
l
f
,
 
t
o
t
a
l
_
c
e
l
l
s
:
 
u
s
i
z
e
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
g
r
o
u
n
d
.
b
e
g
i
n
(
t
o
t
a
l
_
c
e
l
l
s
,
 
P
a
t
h
D
e
s
c
r
i
p
t
o
r
:
:
U
N
V
I
S
I
T
E
D
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
b
r
i
d
g
e
.
b
e
g
i
n
(
t
o
t
a
l
_
c
e
l
l
s
,
 
P
a
t
h
D
e
s
c
r
i
p
t
o
r
:
:
U
N
V
I
S
I
T
E
D
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
o
p
e
n
.
c
l
e
a
r
(
)
;
 
 
 
 
}
}
t
h
r
e
a
d
_
l
o
c
a
l
!
 
{
 
 
 
 
/
/
/
 
T
h
r
e
a
d
-
l
o
c
a
l
 
r
e
u
s
a
b
l
e
 
A
*
 
s
c
r
a
t
c
h
.
 
S
a
f
e
 
b
e
c
a
u
s
e
:
 
 
 
 
/
/
/
 
 
 
-
 
e
a
c
h
 
t
h
r
e
a
d
 
h
a
s
 
i
t
s
 
o
w
n
 
(
t
h
e
 
b
a
t
c
h
e
d
 
p
a
t
h
 
s
e
a
r
c
h
e
s
,
 
 
 
 
/
/
/
 
 
 
 
 
`
m
o
v
e
m
e
n
t
:
:
p
a
t
h
_
b
a
t
c
h
`
,
 
r
u
n
 
A
*
 
o
n
 
w
o
r
k
e
r
 
t
h
r
e
a
d
s
)
,
 
 
 
 
/
/
/
 
 
 
-
 
A
*
 
n
e
v
e
r
 
r
e
c
u
r
s
i
v
e
l
y
 
i
n
v
o
k
e
s
 
A
*
 
(
n
o
 
r
e
e
n
t
r
a
n
c
y
)
,
 
 
 
 
/
/
/
 
 
 
-
 
t
h
e
 
w
o
r
k
s
p
a
c
e
 
h
o
l
d
s
 
z
e
r
o
 
h
a
s
h
e
d
 
s
i
m
 
s
t
a
t
e
 
—
 
p
u
r
e
 
s
c
r
a
t
c
h
.
 
 
 
 
/
/
/
 
`
t
r
y
_
b
o
r
r
o
w
_
m
u
t
`
 
p
a
n
i
c
s
 
w
i
t
h
 
a
 
c
l
e
a
r
 
m
e
s
s
a
g
e
 
i
f
 
e
i
t
h
e
r
 
i
n
v
a
r
i
a
n
t
 
i
s
 
 
 
 
/
/
/
 
e
v
e
r
 
b
r
o
k
e
n
 
b
y
 
a
 
f
u
t
u
r
e
 
r
e
f
a
c
t
o
r
.
 
 
 
 
s
t
a
t
i
c
 
P
A
T
H
F
I
N
D
_
W
O
R
K
S
P
A
C
E
:
 
R
e
f
C
e
l
l
<
P
a
t
h
f
i
n
d
W
o
r
k
s
p
a
c
e
>
 
=
 
 
 
 
 
 
 
 
R
e
f
C
e
l
l
:
:
n
e
w
(
P
a
t
h
f
i
n
d
W
o
r
k
s
p
a
c
e
:
:
d
e
f
a
u
l
t
(
)
)
;
}
/
/
/
 
R
u
n
 
`
b
o
d
y
`
 
w
i
t
h
 
e
x
c
l
u
s
i
v
e
 
m
u
t
a
b
l
e
 
a
c
c
e
s
s
 
t
o
 
t
h
e
 
t
h
r
e
a
d
-
l
o
c
a
l
 
A
*
 
w
o
r
k
s
p
a
c
e
,
/
/
/
 
r
e
s
e
t
 
f
o
r
 
a
 
s
e
a
r
c
h
 
o
v
e
r
 
`
t
o
t
a
l
_
c
e
l
l
s
`
 
c
e
l
l
s
.
f
n
 
w
i
t
h
_
p
a
t
h
f
i
n
d
_
w
o
r
k
s
p
a
c
e
<
R
>
(
 
 
 
 
t
o
t
a
l
_
c
e
l
l
s
:
 
u
s
i
z
e
,
 
 
 
 
b
o
d
y
:
 
i
m
p
l
 
F
n
O
n
c
e
(
&
m
u
t
 
P
a
t
h
f
i
n
d
W
o
r
k
s
p
a
c
e
)
 
-
>
 
R
,
)
 
-
>
 
R
 
{
 
 
 
 
P
A
T
H
F
I
N
D
_
W
O
R
K
S
P
A
C
E
.
w
i
t
h
(
|
c
e
l
l
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
w
s
 
=
 
c
e
l
l
 
 
 
 
 
 
 
 
 
 
 
 
.
t
r
y
_
b
o
r
r
o
w
_
m
u
t
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
P
A
T
H
F
I
N
D
_
W
O
R
K
S
P
A
C
E
 
r
e
-
e
n
t
e
r
e
d
 
—
 
A
*
 
i
s
 
n
o
t
 
a
l
l
o
w
e
d
 
t
o
 
c
a
l
l
 
A
*
 
r
e
c
u
r
s
i
v
e
l
y
"
)
;
 
 
 
 
 
 
 
 
w
s
.
r
e
s
e
t
(
t
o
t
a
l
_
c
e
l
l
s
)
;
 
 
 
 
 
 
 
 
b
o
d
y
(
&
m
u
t
 
w
s
)
 
 
 
 
}
)
}
t
h
r
e
a
d
_
l
o
c
a
l
!
 
{
 
 
 
 
/
/
/
 
T
h
e
 
e
x
p
a
n
s
i
o
n
s
 
t
h
i
s
 
t
h
r
e
a
d
'
s
 
f
i
n
i
s
h
e
d
 
s
e
a
r
c
h
e
s
 
(
[
`
a
s
t
a
r
_
s
e
a
r
c
h
`
]
)
 
 
 
 
/
/
/
 
h
a
v
e
 
m
a
d
e
,
 
f
o
r
 
[
`
s
e
a
r
c
h
_
s
t
e
p
s
`
]
.
 
 
 
 
s
t
a
t
i
c
 
S
E
A
R
C
H
_
S
T
E
P
S
:
 
C
e
l
l
<
u
6
4
>
 
=
 
c
o
n
s
t
 
{
 
C
e
l
l
:
:
n
e
w
(
0
)
 
}
;
}
/
/
/
 
T
h
e
 
e
x
p
a
n
s
i
o
n
s
 
t
h
i
s
 
t
h
r
e
a
d
'
s
 
f
i
n
i
s
h
e
d
 
s
e
a
r
c
h
e
s
 
h
a
v
e
 
m
a
d
e
.
 
V
E
R
A
-
o
n
l
y
:
 
t
h
e
/
/
/
 
p
a
t
h
 
b
a
t
c
h
 
m
e
a
s
u
r
e
s
 
a
 
s
e
a
r
c
h
'
s
 
w
o
r
k
 
b
y
 
t
h
e
 
d
i
f
f
e
r
e
n
c
e
 
a
c
r
o
s
s
 
i
t
.
 
W
o
r
k
/
/
/
 
t
h
a
t
 
w
a
i
t
s
 
o
n
 
t
h
e
 
w
o
r
k
e
r
 
p
o
o
l
 
m
a
y
 
r
u
n
 
o
t
h
e
r
 
i
t
e
m
s
 
o
n
 
t
h
i
s
 
t
h
r
e
a
d
,
 
w
h
o
s
e
/
/
/
 
s
e
a
r
c
h
e
s
 
w
o
u
l
d
 
c
o
u
n
t
 
t
o
o
.
p
u
b
(
c
r
a
t
e
)
 
f
n
 
s
e
a
r
c
h
_
s
t
e
p
s
(
)
 
-
>
 
u
6
4
 
{
 
 
 
 
S
E
A
R
C
H
_
S
T
E
P
S
.
w
i
t
h
(
C
e
l
l
:
:
g
e
t
)
}
/
/
/
 
T
h
e
 
e
x
p
a
n
s
i
o
n
s
 
b
e
t
w
e
e
n
 
t
w
o
 
a
s
k
s
 
o
f
 
[
`
S
e
a
r
c
h
F
o
o
t
E
n
t
r
y
:
:
k
e
e
p
s
_
s
e
a
r
c
h
i
n
g
`
]
.
c
o
n
s
t
 
P
R
O
G
R
E
S
S
_
S
T
R
I
D
E
:
 
u
3
2
 
=
 
1
0
2
4
;
/
/
/
 
T
h
e
 
e
x
p
a
n
s
i
o
n
s
 
a
 
s
e
a
r
c
h
 
m
a
y
 
m
a
k
e
.
 
`
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
`
 
t
a
k
e
s
 
i
t
s
 
l
i
m
i
t
 
a
s
 
a
n
/
/
/
 
a
r
g
u
m
e
n
t
 
a
n
d
 
r
e
s
o
l
v
e
s
 
a
 
n
e
g
a
t
i
v
e
 
o
n
e
 
t
o
 
`
0
x
F
F
F
7
`
 
(
`
0
x
0
0
4
2
9
D
5
1
.
.
0
x
0
0
4
2
9
D
5
9
`
)
;
/
/
/
 
b
o
t
h
 
c
a
l
l
e
r
s
 
(
`
0
x
0
0
4
C
B
C
1
E
`
,
 
`
0
x
0
0
5
0
4
D
9
B
`
)
 
p
a
s
s
 
-
1
.
 
T
h
e
 
l
o
o
p
 
t
e
s
t
s
 
i
t
/
/
/
 
b
e
f
o
r
e
 
e
a
c
h
 
n
o
d
e
'
s
 
g
o
a
l
 
t
e
s
t
 
(
`
0
x
0
0
4
2
9
D
6
D
.
.
0
x
0
0
4
2
9
D
7
9
`
)
.
p
u
b
(
c
r
a
t
e
)
 
c
o
n
s
t
 
M
A
X
_
S
E
A
R
C
H
_
N
O
D
E
S
:
 
u
3
2
 
=
 
0
x
F
F
F
7
;
/
/
/
 
A
 
r
o
u
t
e
 
f
o
u
n
d
 
a
f
t
e
r
 
e
x
a
c
t
l
y
 
t
h
i
s
 
m
a
n
y
 
e
x
p
a
n
s
i
o
n
s
 
i
s
 
r
e
f
u
s
e
d
 
(
`
C
M
P
/
/
/
 
E
C
X
,
0
x
2
7
1
0
`
 
a
t
 
`
0
x
0
0
4
2
A
3
E
2
`
)
,
 
w
h
e
t
h
e
r
 
a
t
 
t
h
e
 
g
o
a
l
 
o
r
 
a
t
 
t
h
e
 
b
l
o
c
k
e
d
-
g
o
a
l
/
/
/
 
t
a
i
l
.
c
o
n
s
t
 
R
E
F
U
S
E
D
_
E
X
P
A
N
S
I
O
N
_
C
O
U
N
T
:
 
u
3
2
 
=
 
1
0
_
0
0
0
;
/
/
/
 
C
o
d
e
-
2
 
(
f
r
i
e
n
d
l
y
 
m
o
v
i
n
g
)
 
c
o
s
t
 
m
u
l
t
i
p
l
i
e
r
s
 
o
f
 
`
A
S
t
a
r
_
c
o
m
p
u
t
e
_
e
d
g
e
_
c
o
s
t
`
/
/
/
 
(
`
0
x
0
0
4
2
9
8
3
0
`
)
.
 
S
e
e
 
[
`
c
o
d
e
2
_
m
u
l
t
i
p
l
i
e
r
`
]
.
c
o
n
s
t
 
C
O
D
E
2
_
M
U
L
T
_
C
L
E
A
R
I
N
G
:
 
i
3
2
 
=
 
1
;
 
/
/
 
t
h
e
 
c
l
a
s
s
 
b
a
s
e
:
 
t
h
e
 
c
h
a
i
n
 
c
l
e
a
r
s
c
o
n
s
t
 
C
O
D
E
2
_
M
U
L
T
_
J
A
M
:
 
i
3
2
 
=
 
4
;
 
/
/
 
a
 
n
o
n
z
e
r
o
 
u
r
g
e
n
c
y
,
 
o
r
 
a
 
j
a
m
m
e
d
 
c
h
a
i
n
c
o
n
s
t
 
C
O
D
E
2
_
M
U
L
T
_
R
O
U
T
E
_
A
R
O
U
N
D
:
 
i
3
2
 
=
 
1
0
0
0
;
 
/
/
 
u
r
g
e
n
c
y
 
2
:
 
r
o
u
t
e
 
a
r
o
u
n
d
/
/
/
 
T
h
e
 
o
b
j
e
c
t
s
 
t
h
e
 
u
r
g
e
n
c
y
-
0
 
c
h
a
i
n
 
t
e
s
t
s
 
b
e
f
o
r
e
 
i
t
 
j
a
m
s
:
 
i
t
s
 
l
o
o
p
 
c
o
u
n
t
e
r
/
/
/
 
r
u
n
s
 
t
o
 
1
0
 
(
`
0
x
0
0
4
2
9
9
7
8
.
.
0
x
0
0
4
2
9
9
7
E
`
)
.
p
u
b
(
c
r
a
t
e
)
 
c
o
n
s
t
 
C
O
D
E
2
_
C
H
A
I
N
_
M
A
X
_
H
O
P
S
:
 
u
s
i
z
e
 
=
 
1
0
;
/
/
/
 
T
h
e
 
c
o
d
e
-
2
 
m
u
l
t
i
p
l
i
e
r
 
o
f
 
`
A
S
t
a
r
_
c
o
m
p
u
t
e
_
e
d
g
e
_
c
o
s
t
 
@
 
0
x
0
0
4
2
9
8
3
0
`
/
/
/
 
(
`
0
x
0
0
4
2
9
8
7
8
.
.
0
x
0
0
4
2
9
9
A
6
`
)
.
 
A
 
n
o
n
z
e
r
o
 
u
r
g
e
n
c
y
 
(
`
P
a
t
h
f
i
n
d
e
r
C
l
a
s
s
+
0
x
3
C
`
)
/
/
/
 
j
a
m
s
 
(
4
.
0
)
,
 
a
n
d
 
u
r
g
e
n
c
y
 
2
 
r
o
u
t
e
s
 
a
r
o
u
n
d
 
(
1
0
0
0
.
0
)
;
 
u
r
g
e
n
c
y
 
0
 
a
s
k
s
/
/
/
 
`
c
h
a
i
n
_
j
a
m
s
`
 
w
h
e
t
h
e
r
 
t
h
e
 
t
r
a
f
f
i
c
 
a
h
e
a
d
 
j
a
m
s
 
(
4
.
0
)
 
o
r
 
c
l
e
a
r
s
,
 
k
e
e
p
i
n
g
 
t
h
e
/
/
/
 
c
l
a
s
s
 
b
a
s
e
 
(
1
.
0
)
.
p
u
b
(
c
r
a
t
e
)
 
f
n
 
c
o
d
e
2
_
m
u
l
t
i
p
l
i
e
r
<
E
>
(
 
 
 
 
u
r
g
e
n
c
y
:
 
u
8
,
 
 
 
 
c
h
a
i
n
_
j
a
m
s
:
 
i
m
p
l
 
F
n
O
n
c
e
(
)
 
-
>
 
R
e
s
u
l
t
<
b
o
o
l
,
 
E
>
,
)
 
-
>
 
R
e
s
u
l
t
<
i
3
2
,
 
E
>
 
{
 
 
 
 
O
k
(
m
a
t
c
h
 
u
r
g
e
n
c
y
 
{
 
 
 
 
 
 
 
 
0
 
i
f
 
c
h
a
i
n
_
j
a
m
s
(
)
?
 
=
>
 
C
O
D
E
2
_
M
U
L
T
_
J
A
M
,
 
 
 
 
 
 
 
 
0
 
=
>
 
C
O
D
E
2
_
M
U
L
T
_
C
L
E
A
R
I
N
G
,
 
 
 
 
 
 
 
 
2
 
=
>
 
C
O
D
E
2
_
M
U
L
T
_
R
O
U
T
E
_
A
R
O
U
N
D
,
 
 
 
 
 
 
 
 
_
 
=
>
 
C
O
D
E
2
_
M
U
L
T
_
J
A
M
,
 
 
 
 
}
)
}
/
/
/
 
T
e
m
p
o
r
a
r
y
 
A
*
 
m
a
r
k
e
r
 
c
o
s
t
 
m
u
l
t
i
p
l
i
e
r
 
f
o
r
 
`
C
e
l
l
C
l
a
s
s
+
0
x
1
4
0
 
&
 
0
x
4
0
0
0
0
`
.
/
/
/
 
T
h
e
 
o
r
i
g
i
n
a
l
 
t
o
g
g
l
e
s
 
t
h
i
s
 
b
i
t
 
a
r
o
u
n
d
 
o
n
e
 
s
e
a
r
c
h
;
 
R
u
s
t
 
m
o
d
e
l
s
 
i
t
 
a
s
 
a
/
/
/
 
s
e
a
r
c
h
-
s
c
o
p
e
d
 
o
v
e
r
l
a
y
 
i
n
s
t
e
a
d
 
o
f
 
m
u
t
a
t
i
n
g
 
p
e
r
s
i
s
t
e
n
t
 
`
P
a
t
h
G
r
i
d
`
 
c
e
l
l
s
.
c
o
n
s
t
 
S
E
A
R
C
H
_
M
A
R
K
E
R
_
C
O
S
T
_
M
U
L
T
I
P
L
I
E
R
:
 
i
3
2
 
=
 
4
;
/
/
/
 
S
e
a
r
c
h
-
s
c
o
p
e
d
 
d
e
s
t
i
n
a
t
i
o
n
-
c
e
l
l
 
c
o
s
t
 
o
v
e
r
l
a
y
 
f
o
r
 
t
h
e
 
g
a
m
e
m
d
.
e
x
e
 
t
e
m
p
o
r
a
r
y
/
/
/
 
`
C
e
l
l
C
l
a
s
s
+
0
x
1
4
0
 
&
 
0
x
4
0
0
0
0
`
 
A
*
 
m
a
r
k
e
r
.
/
/
/
/
/
/
 
M
a
r
k
i
n
g
 
u
s
e
s
 
X
O
R
 
p
a
r
i
t
y
:
 
t
o
g
g
l
i
n
g
 
t
h
e
 
s
a
m
e
 
c
e
l
l
 
t
w
i
c
e
 
c
a
n
c
e
l
s
 
i
t
,
 
m
a
t
c
h
i
n
g
/
/
/
 
t
h
e
 
o
r
i
g
i
n
a
l
 
b
i
t
w
i
s
e
 
l
i
f
e
c
y
c
l
e
 
a
n
d
 
p
e
e
r
-
p
a
t
h
 
r
e
p
l
a
y
 
b
e
h
a
v
i
o
r
.
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
D
e
f
a
u
l
t
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
)
]
p
u
b
 
s
t
r
u
c
t
 
S
e
a
r
c
h
M
a
r
k
e
r
O
v
e
r
l
a
y
 
{
 
 
 
 
/
/
/
 
T
h
e
 
m
a
r
k
e
d
 
c
e
l
l
s
 
a
s
 
`
x
 
<
<
 
1
6
 
|
 
y
`
,
 
a
s
c
e
n
d
i
n
g
.
 
A
*
 
a
s
k
s
 
a
b
o
u
t
 
m
o
s
t
 
 
 
 
/
/
/
 
c
a
n
d
i
d
a
t
e
s
 
i
t
 
c
r
e
a
t
e
s
,
 
s
o
 
a
 
l
o
o
k
u
p
 
i
s
 
a
 
b
i
n
a
r
y
 
s
e
a
r
c
h
 
o
f
 
o
n
e
 
s
m
a
l
l
 
 
 
 
/
/
/
 
a
r
r
a
y
,
 
a
n
d
 
a
 
c
e
l
l
 
o
u
t
s
i
d
e
 
t
h
e
 
m
a
r
k
e
d
 
r
a
n
g
e
 
i
s
 
a
n
s
w
e
r
e
d
 
a
t
 
o
n
c
e
.
 
 
 
 
c
e
l
l
s
:
 
V
e
c
<
u
3
2
>
,
}
i
m
p
l
 
S
e
a
r
c
h
M
a
r
k
e
r
O
v
e
r
l
a
y
 
{
 
 
 
 
p
u
b
 
f
n
 
n
e
w
(
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
d
e
f
a
u
l
t
(
)
 
 
 
 
}
 
 
 
 
f
n
 
k
e
y
(
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
)
 
-
>
 
u
3
2
 
{
 
 
 
 
 
 
 
 
u
3
2
:
:
f
r
o
m
(
c
e
l
l
.
0
)
 
<
<
 
1
6
 
|
 
u
3
2
:
:
f
r
o
m
(
c
e
l
l
.
1
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
t
o
g
g
l
e
(
&
m
u
t
 
s
e
l
f
,
 
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
)
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
s
e
l
f
.
c
e
l
l
s
.
b
i
n
a
r
y
_
s
e
a
r
c
h
(
&
S
e
l
f
:
:
k
e
y
(
c
e
l
l
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
a
t
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
.
r
e
m
o
v
e
(
a
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
a
t
)
 
=
>
 
s
e
l
f
.
c
e
l
l
s
.
i
n
s
e
r
t
(
a
t
,
 
S
e
l
f
:
:
k
e
y
(
c
e
l
l
)
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
c
o
n
t
a
i
n
s
(
&
s
e
l
f
,
 
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
k
e
y
 
=
 
S
e
l
f
:
:
k
e
y
(
c
e
l
l
)
;
 
 
 
 
 
 
 
 
m
a
t
c
h
 
(
s
e
l
f
.
c
e
l
l
s
.
f
i
r
s
t
(
)
,
 
s
e
l
f
.
c
e
l
l
s
.
l
a
s
t
(
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
(
S
o
m
e
(
&
f
i
r
s
t
)
,
 
S
o
m
e
(
&
l
a
s
t
)
)
 
i
f
 
(
f
i
r
s
t
.
.
=
l
a
s
t
)
.
c
o
n
t
a
i
n
s
(
&
k
e
y
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
.
b
i
n
a
r
y
_
s
e
a
r
c
h
(
&
k
e
y
)
.
i
s
_
o
k
(
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
_
 
=
>
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
#
[
c
f
g
(
t
e
s
t
)
]
 
 
 
 
p
u
b
 
f
n
 
i
s
_
e
m
p
t
y
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
.
i
s
_
e
m
p
t
y
(
)
 
 
 
 
}
}
/
/
/
 
P
e
r
-
c
e
l
l
 
c
o
u
n
t
 
o
f
 
a
d
j
a
c
e
n
t
 
d
y
n
a
m
i
c
 
b
l
o
c
k
e
r
s
 
u
s
e
d
 
b
y
 
t
h
e
 
h
i
e
r
a
r
c
h
y
 
m
a
r
k
e
r
 
g
a
t
e
.
/
/
/
/
/
/
 
T
h
i
s
 
i
s
 
d
e
l
i
b
e
r
a
t
e
l
y
 
s
u
p
p
l
i
e
d
 
b
y
 
c
a
l
l
e
r
s
 
i
n
s
t
e
a
d
 
o
f
 
i
n
f
e
r
r
e
d
 
i
n
s
i
d
e
 
A
*
:
 
a
/
/
/
 
m
i
s
s
i
n
g
 
c
o
u
n
t
 
s
u
r
f
a
c
e
 
m
u
s
t
 
n
o
t
 
b
e
 
i
n
t
e
r
p
r
e
t
e
d
 
a
s
 
"
a
l
l
 
c
o
u
n
t
s
 
a
r
e
 
z
e
r
o
"
.
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
)
]
p
u
b
(
c
r
a
t
e
)
 
s
t
r
u
c
t
 
B
l
o
c
k
e
r
N
e
i
g
h
b
o
r
C
o
u
n
t
s
 
{
 
 
 
 
w
i
d
t
h
:
 
u
1
6
,
 
 
 
 
h
e
i
g
h
t
:
 
u
1
6
,
 
 
 
 
c
o
u
n
t
s
:
 
V
e
c
<
u
8
>
,
}
i
m
p
l
 
B
l
o
c
k
e
r
N
e
i
g
h
b
o
r
C
o
u
n
t
s
 
{
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
n
e
w
(
w
i
d
t
h
:
 
u
1
6
,
 
h
e
i
g
h
t
:
 
u
1
6
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
w
i
d
t
h
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
u
n
t
s
:
 
v
e
c
!
[
0
;
 
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
*
 
h
e
i
g
h
t
 
a
s
 
u
s
i
z
e
]
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
f
r
o
m
_
r
e
t
a
i
n
e
d
_
w
a
l
l
_
p
l
a
n
e
(
 
 
 
 
 
 
 
 
w
i
d
t
h
:
 
u
1
6
,
 
 
 
 
 
 
 
 
h
e
i
g
h
t
:
 
u
1
6
,
 
 
 
 
 
 
 
 
c
o
u
n
t
s
:
 
&
c
r
a
t
e
:
:
u
t
i
l
:
:
s
y
n
c
e
d
:
:
C
h
u
n
k
e
d
V
e
c
<
u
8
>
,
 
 
 
 
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
c
o
u
n
t
s
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
u
s
i
z
e
:
:
f
r
o
m
(
w
i
d
t
h
)
 
*
 
u
s
i
z
e
:
:
f
r
o
m
(
h
e
i
g
h
t
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
r
e
t
a
i
n
e
d
 
w
a
l
l
-
n
e
i
g
h
b
o
r
 
p
l
a
n
e
 
m
u
s
t
 
m
a
t
c
h
 
p
a
t
h
f
i
n
d
i
n
g
 
d
i
m
e
n
s
i
o
n
s
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
w
i
d
t
h
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
u
n
t
s
:
 
c
o
u
n
t
s
.
t
o
_
v
e
c
(
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
a
p
p
l
y
_
r
e
t
a
i
n
e
d
_
d
e
l
t
a
(
&
m
u
t
 
s
e
l
f
,
 
i
n
d
e
x
:
 
u
s
i
z
e
,
 
d
e
l
t
a
:
 
u
8
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
u
n
t
s
[
i
n
d
e
x
]
 
=
 
s
e
l
f
.
c
o
u
n
t
s
[
i
n
d
e
x
]
.
w
r
a
p
p
i
n
g
_
a
d
d
(
d
e
l
t
a
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
B
r
i
n
g
 
t
h
e
 
r
e
t
a
i
n
e
d
 
w
a
l
l
/
F
o
o
t
 
p
a
r
t
 
o
f
 
t
h
e
s
e
 
c
o
u
n
t
s
 
f
r
o
m
 
`
k
e
p
t
`
 
t
o
 
 
 
 
/
/
/
 
`
n
o
w
`
,
 
c
e
l
l
 
b
y
 
c
e
l
l
,
 
a
n
d
 
m
a
k
e
 
`
k
e
p
t
`
 
a
 
c
o
p
y
 
o
f
 
`
n
o
w
`
.
 
T
h
e
 
c
o
u
n
t
s
 
w
r
a
p
,
 
 
 
 
/
/
/
 
s
o
 
t
h
i
s
 
i
s
 
e
v
e
r
y
 
d
e
l
t
a
 
b
e
t
w
e
e
n
 
t
h
e
m
 
a
p
p
l
i
e
d
 
a
t
 
o
n
c
e
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
a
p
p
l
y
_
r
e
t
a
i
n
e
d
_
d
i
f
f
e
r
e
n
c
e
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
k
e
p
t
:
 
&
m
u
t
 
[
u
8
]
,
 
 
 
 
 
 
 
 
n
o
w
:
 
&
c
r
a
t
e
:
:
u
t
i
l
:
:
s
y
n
c
e
d
:
:
C
h
u
n
k
e
d
V
e
c
<
u
8
>
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
(
k
e
p
t
.
l
e
n
(
)
,
 
n
o
w
.
l
e
n
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
s
e
l
f
.
c
o
u
n
t
s
.
l
e
n
(
)
,
 
s
e
l
f
.
c
o
u
n
t
s
.
l
e
n
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
r
e
t
a
i
n
e
d
 
w
a
l
l
-
n
e
i
g
h
b
o
r
 
p
l
a
n
e
 
m
u
s
t
 
m
a
t
c
h
 
p
a
t
h
f
i
n
d
i
n
g
 
d
i
m
e
n
s
i
o
n
s
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
f
o
r
 
(
(
c
o
u
n
t
,
 
k
e
p
t
)
,
 
&
n
o
w
)
 
i
n
 
s
e
l
f
.
c
o
u
n
t
s
.
i
t
e
r
_
m
u
t
(
)
.
z
i
p
(
k
e
p
t
.
i
t
e
r
_
m
u
t
(
)
)
.
z
i
p
(
n
o
w
.
i
t
e
r
(
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
*
c
o
u
n
t
 
=
 
c
o
u
n
t
.
w
r
a
p
p
i
n
g
_
a
d
d
(
n
o
w
.
w
r
a
p
p
i
n
g
_
s
u
b
(
*
k
e
p
t
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
*
k
e
p
t
 
=
 
n
o
w
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
s
e
t
_
c
o
u
n
t
(
&
m
u
t
 
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
,
 
c
o
u
n
t
:
 
u
8
)
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
<
 
s
e
l
f
.
w
i
d
t
h
 
&
&
 
y
 
<
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
d
x
 
=
 
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
u
n
t
s
[
i
d
x
]
 
=
 
c
o
u
n
t
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
a
d
d
_
s
i
n
g
l
e
_
c
e
l
l
_
n
e
i
g
h
b
o
r
_
s
o
u
r
c
e
(
&
m
u
t
 
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
{
 
 
 
 
 
 
 
 
f
o
r
 
d
y
 
i
n
 
-
1
i
3
2
.
.
=
1
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
d
x
 
i
n
 
-
1
i
3
2
.
.
=
1
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
d
x
 
=
=
 
0
 
&
&
 
d
y
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
i
n
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
i
n
c
r
e
m
e
n
t
_
i
3
2
(
x
 
a
s
 
i
3
2
 
+
 
d
x
,
 
y
 
a
s
 
i
3
2
 
+
 
d
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
v
e
r
s
e
 
o
n
e
 
s
i
n
g
l
e
-
c
e
l
l
 
p
r
o
d
u
c
e
r
'
s
 
e
i
g
h
t
 
r
a
w
-
b
y
t
e
 
n
e
i
g
h
b
o
r
 
i
n
c
r
e
m
e
n
t
s
.
 
 
 
 
/
/
/
 
T
h
e
 
c
o
u
n
t
s
 
w
r
a
p
,
 
s
o
 
t
h
i
s
 
i
s
 
t
h
e
 
e
x
a
c
t
 
i
n
v
e
r
s
e
 
o
f
 
t
h
e
 
a
d
d
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
r
e
m
o
v
e
_
s
i
n
g
l
e
_
c
e
l
l
_
n
e
i
g
h
b
o
r
_
s
o
u
r
c
e
(
&
m
u
t
 
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
{
 
 
 
 
 
 
 
 
f
o
r
 
d
y
 
i
n
 
-
1
i
3
2
.
.
=
1
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
d
x
 
i
n
 
-
1
i
3
2
.
.
=
1
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
d
x
 
=
=
 
0
 
&
&
 
d
y
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
i
n
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
d
e
c
r
e
m
e
n
t
_
i
3
2
(
x
 
a
s
 
i
3
2
 
+
 
d
x
,
 
y
 
a
s
 
i
3
2
 
+
 
d
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
a
d
d
_
b
u
i
l
d
i
n
g
_
e
x
p
a
n
d
e
d
_
f
o
u
n
d
a
t
i
o
n
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
o
r
i
g
i
n
_
x
:
 
u
1
6
,
 
 
 
 
 
 
 
 
o
r
i
g
i
n
_
y
:
 
u
1
6
,
 
 
 
 
 
 
 
 
w
i
d
t
h
:
 
u
1
6
,
 
 
 
 
 
 
 
 
h
e
i
g
h
t
:
 
u
1
6
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
i
n
_
x
 
=
 
o
r
i
g
i
n
_
x
 
a
s
 
i
3
2
 
-
 
1
;
 
 
 
 
 
 
 
 
l
e
t
 
m
i
n
_
y
 
=
 
o
r
i
g
i
n
_
y
 
a
s
 
i
3
2
 
-
 
1
;
 
 
 
 
 
 
 
 
l
e
t
 
m
a
x
_
x
 
=
 
o
r
i
g
i
n
_
x
 
a
s
 
i
3
2
 
+
 
w
i
d
t
h
 
a
s
 
i
3
2
;
 
 
 
 
 
 
 
 
l
e
t
 
m
a
x
_
y
 
=
 
o
r
i
g
i
n
_
y
 
a
s
 
i
3
2
 
+
 
h
e
i
g
h
t
 
a
s
 
i
3
2
;
 
 
 
 
 
 
 
 
f
o
r
 
y
 
i
n
 
m
i
n
_
y
.
.
=
m
a
x
_
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
x
 
i
n
 
m
i
n
_
x
.
.
=
m
a
x
_
x
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
i
n
c
r
e
m
e
n
t
_
i
3
2
(
x
,
 
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
v
e
r
s
e
 
[
`
S
e
l
f
:
:
a
d
d
_
b
u
i
l
d
i
n
g
_
e
x
p
a
n
d
e
d
_
f
o
u
n
d
a
t
i
o
n
`
]
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
r
e
m
o
v
e
_
b
u
i
l
d
i
n
g
_
e
x
p
a
n
d
e
d
_
f
o
u
n
d
a
t
i
o
n
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
o
r
i
g
i
n
_
x
:
 
u
1
6
,
 
 
 
 
 
 
 
 
o
r
i
g
i
n
_
y
:
 
u
1
6
,
 
 
 
 
 
 
 
 
w
i
d
t
h
:
 
u
1
6
,
 
 
 
 
 
 
 
 
h
e
i
g
h
t
:
 
u
1
6
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
i
n
_
x
 
=
 
o
r
i
g
i
n
_
x
 
a
s
 
i
3
2
 
-
 
1
;
 
 
 
 
 
 
 
 
l
e
t
 
m
i
n
_
y
 
=
 
o
r
i
g
i
n
_
y
 
a
s
 
i
3
2
 
-
 
1
;
 
 
 
 
 
 
 
 
l
e
t
 
m
a
x
_
x
 
=
 
o
r
i
g
i
n
_
x
 
a
s
 
i
3
2
 
+
 
w
i
d
t
h
 
a
s
 
i
3
2
;
 
 
 
 
 
 
 
 
l
e
t
 
m
a
x
_
y
 
=
 
o
r
i
g
i
n
_
y
 
a
s
 
i
3
2
 
+
 
h
e
i
g
h
t
 
a
s
 
i
3
2
;
 
 
 
 
 
 
 
 
f
o
r
 
y
 
i
n
 
m
i
n
_
y
.
.
=
m
a
x
_
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
x
 
i
n
 
m
i
n
_
x
.
.
=
m
a
x
_
x
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
d
e
c
r
e
m
e
n
t
_
i
3
2
(
x
,
 
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
f
n
 
i
n
c
r
e
m
e
n
t
_
i
3
2
(
&
m
u
t
 
s
e
l
f
,
 
x
:
 
i
3
2
,
 
y
:
 
i
3
2
)
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
<
 
0
 
|
|
 
y
 
<
 
0
 
|
|
 
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
i
3
2
 
|
|
 
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
a
s
 
i
3
2
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
i
d
x
 
=
 
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
u
n
t
s
[
i
d
x
]
 
=
 
s
e
l
f
.
c
o
u
n
t
s
[
i
d
x
]
.
w
r
a
p
p
i
n
g
_
a
d
d
(
1
)
;
 
 
 
 
}
 
 
 
 
f
n
 
d
e
c
r
e
m
e
n
t
_
i
3
2
(
&
m
u
t
 
s
e
l
f
,
 
x
:
 
i
3
2
,
 
y
:
 
i
3
2
)
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
<
 
0
 
|
|
 
y
 
<
 
0
 
|
|
 
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
i
3
2
 
|
|
 
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
a
s
 
i
3
2
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
i
d
x
 
=
 
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
u
n
t
s
[
i
d
x
]
 
=
 
s
e
l
f
.
c
o
u
n
t
s
[
i
d
x
]
.
w
r
a
p
p
i
n
g
_
s
u
b
(
1
)
;
 
 
 
 
}
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
c
o
u
n
t
_
a
t
(
&
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
-
>
 
u
8
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
|
|
 
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
0
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
u
n
t
s
[
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
]
 
 
 
 
}
}
/
/
/
 
A
*
 
e
x
p
a
n
s
i
o
n
 
g
a
t
e
 
p
r
o
d
u
c
e
d
 
b
y
 
`
Z
o
n
e
_
p
r
e
c
h
e
c
k
`
,
 
w
i
t
h
 
t
h
e
 
p
r
e
c
h
e
c
k
'
s
/
/
/
 
l
e
v
e
l
-
0
 
r
o
u
t
e
 
t
h
e
 
s
e
a
r
c
h
'
s
 
[
`
R
o
u
t
e
P
r
o
g
r
e
s
s
`
]
 
f
o
l
l
o
w
s
.
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
)
]
p
u
b
(
c
r
a
t
e
)
 
s
t
r
u
c
t
 
H
i
e
r
a
r
c
h
y
G
a
t
e
<
'
a
>
 
{
 
 
 
 
p
u
b
 
l
e
v
e
l
0
_
z
o
n
e
s
:
 
&
'
a
 
Z
o
n
e
L
e
v
e
l
G
r
a
p
h
,
 
 
 
 
p
u
b
 
m
a
r
k
e
d
_
l
e
v
e
l
0
:
 
&
'
a
 
M
a
r
k
e
d
Z
o
n
e
s
,
 
 
 
 
p
u
b
 
b
l
o
c
k
e
r
_
n
e
i
g
h
b
o
r
_
c
o
u
n
t
s
:
 
&
'
a
 
B
l
o
c
k
e
r
N
e
i
g
h
b
o
r
C
o
u
n
t
s
,
 
 
 
 
/
/
/
 
T
h
e
 
p
r
e
c
h
e
c
k
'
s
 
l
e
v
e
l
-
0
 
r
o
u
t
e
,
 
s
t
a
r
t
 
z
o
n
e
 
f
i
r
s
t
 
(
`
P
a
t
h
f
i
n
d
e
r
C
l
a
s
s
+
0
x
B
C
`
)
.
 
 
 
 
p
u
b
 
l
e
v
e
l
0
_
r
o
u
t
e
:
 
&
'
a
 
[
Z
o
n
e
I
d
]
,
}
/
/
/
 
H
o
w
 
f
a
r
 
a
 
c
o
r
r
i
d
o
r
 
s
e
a
r
c
h
 
g
o
t
 
a
l
o
n
g
 
i
t
s
 
l
e
v
e
l
-
0
 
r
o
u
t
e
:
/
/
/
 
`
P
a
t
h
f
i
n
d
e
r
C
l
a
s
s
+
0
x
6
C
`
,
 
t
h
e
 
i
n
d
e
x
 
o
f
 
t
h
e
 
f
u
r
t
h
e
s
t
 
r
o
u
t
e
 
z
o
n
e
 
r
e
a
c
h
e
d
 
i
n
/
/
/
 
r
o
u
t
e
 
o
r
d
e
r
,
 
a
n
d
 
`
+
0
x
7
0
`
,
 
t
h
e
 
f
i
r
s
t
 
c
e
l
l
 
g
i
v
e
n
 
a
 
n
o
d
e
 
t
h
e
r
e
.
/
/
/
 
`
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
`
 
s
t
a
r
t
s
 
t
h
e
m
 
a
t
 
0
 
a
n
d
 
t
h
e
 
s
t
a
r
t
 
c
e
l
l
/
/
/
 
(
`
0
x
0
0
4
2
9
B
C
D
.
.
0
x
0
0
4
2
9
B
D
A
`
)
;
 
`
U
p
d
a
t
e
H
i
e
r
a
r
c
h
i
c
a
l
E
d
g
e
s
`
 
(
`
0
x
0
0
4
2
C
C
D
0
`
)
/
/
/
 
f
l
o
o
d
s
 
f
r
o
m
 
t
h
e
 
c
e
l
l
 
a
f
t
e
r
 
a
 
f
a
i
l
e
d
 
s
e
a
r
c
h
.
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
)
]
p
u
b
(
c
r
a
t
e
)
 
s
t
r
u
c
t
 
R
o
u
t
e
P
r
o
g
r
e
s
s
 
{
 
 
 
 
p
u
b
 
i
n
d
e
x
:
 
u
s
i
z
e
,
 
 
 
 
p
u
b
 
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
,
}
i
m
p
l
 
H
i
e
r
a
r
c
h
y
G
a
t
e
<
'
_
>
 
{
 
 
 
 
f
n
 
a
l
l
o
w
s
(
&
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
z
o
n
e
 
=
 
s
e
l
f
.
l
e
v
e
l
0
_
z
o
n
e
s
.
z
o
n
e
_
a
t
(
x
,
 
y
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
m
a
r
k
e
d
_
l
e
v
e
l
0
.
c
o
n
t
a
i
n
s
(
&
z
o
n
e
)
 
|
|
 
s
e
l
f
.
b
l
o
c
k
e
r
_
n
e
i
g
h
b
o
r
_
c
o
u
n
t
s
.
c
o
u
n
t
_
a
t
(
x
,
 
y
)
 
!
=
 
0
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
n
o
d
e
 
c
r
e
a
t
e
d
 
a
t
 
`
c
e
l
l
`
 
i
n
 
t
h
e
 
r
o
u
t
e
'
s
 
n
e
x
t
 
z
o
n
e
 
m
o
v
e
s
 
t
h
e
 
p
r
o
g
r
e
s
s
 
 
 
 
/
/
/
 
t
h
e
r
e
 
(
`
0
x
0
0
4
2
A
1
5
9
.
.
0
x
0
0
4
2
A
1
7
8
`
,
 
e
v
e
r
y
 
c
r
e
a
t
e
d
 
n
o
d
e
,
 
t
h
e
 
T
u
b
e
 
e
x
i
t
'
s
 
 
 
 
/
/
/
 
i
n
c
l
u
d
e
d
)
.
 
O
n
e
 
z
o
n
e
 
a
t
 
a
 
t
i
m
e
:
 
t
h
e
 
f
u
r
t
h
e
s
t
 
z
o
n
e
 
i
s
 
t
h
e
 
o
n
e
 
r
e
a
c
h
e
d
 
 
 
 
/
/
/
 
i
n
 
r
o
u
t
e
 
o
r
d
e
r
.
 
R
e
s
i
d
u
a
l
:
 
n
a
t
i
v
e
 
r
e
a
d
s
 
t
h
e
 
r
o
u
t
e
 
w
o
r
d
 
p
a
s
t
 
i
t
s
 
e
n
d
 
 
 
 
/
/
/
 
(
`
+
0
x
B
E
 
+
 
i
n
d
e
x
 
*
 
2
`
)
,
 
a
 
s
t
a
l
e
 
w
o
r
d
 
a
n
 
e
a
r
l
i
e
r
,
 
l
o
n
g
e
r
 
p
r
e
c
h
e
c
k
 
l
e
f
t
 
 
 
 
/
/
/
 
o
n
 
t
h
e
 
s
h
a
r
e
d
 
P
a
t
h
f
i
n
d
e
r
;
 
h
e
r
e
 
t
h
e
 
r
o
u
t
e
 
e
n
d
s
 
t
h
e
r
e
.
 
T
r
i
g
g
e
r
:
 
a
 
 
 
 
/
/
/
 
c
o
r
r
i
d
o
r
 
s
e
a
r
c
h
 
t
h
a
t
 
r
e
a
c
h
e
s
 
t
h
e
 
g
o
a
l
'
s
 
z
o
n
e
,
 
f
a
i
l
s
,
 
a
n
d
 
g
i
v
e
s
 
a
 
n
o
d
e
 
 
 
 
/
/
/
 
i
n
 
t
h
e
 
z
o
n
e
 
t
h
a
t
 
s
t
a
l
e
 
w
o
r
d
 
n
a
m
e
s
.
 
E
f
f
e
c
t
:
 
t
h
e
 
r
e
t
r
y
 
f
l
o
o
d
s
 
f
r
o
m
 
a
n
 
 
 
 
/
/
/
 
e
a
r
l
i
e
r
 
c
e
l
l
.
 
F
r
e
q
u
e
n
c
y
:
 
r
a
r
e
;
 
t
h
e
 
s
e
a
r
c
h
 
m
u
s
t
 
f
a
i
l
 
a
f
t
e
r
 
r
e
a
c
h
i
n
g
 
t
h
e
 
 
 
 
/
/
/
 
g
o
a
l
'
s
 
z
o
n
e
.
 
A
l
s
o
 
n
a
t
i
v
e
 
s
i
g
n
-
e
x
t
e
n
d
s
 
t
h
e
 
c
e
l
l
'
s
 
z
o
n
e
 
w
o
r
d
,
 
s
o
 
a
 
z
o
n
e
 
 
 
 
/
/
/
 
i
d
 
f
r
o
m
 
`
0
x
8
0
0
0
`
 
n
e
v
e
r
 
m
a
t
c
h
e
s
;
 
t
h
e
 
c
o
r
r
i
d
o
r
 
t
e
s
t
 
a
b
o
v
e
 
r
e
a
d
s
 
i
t
 
 
 
 
/
/
/
 
u
n
s
i
g
n
e
d
 
t
o
o
,
 
a
n
d
 
r
e
t
a
i
l
 
m
a
p
s
 
s
t
a
y
 
f
a
r
 
b
e
l
o
w
 
t
h
a
t
 
m
a
n
y
 
z
o
n
e
s
.
 
 
 
 
f
n
 
a
d
v
a
n
c
e
(
&
s
e
l
f
,
 
p
r
o
g
r
e
s
s
:
 
&
m
u
t
 
R
o
u
t
e
P
r
o
g
r
e
s
s
,
 
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
n
e
x
t
 
=
 
s
e
l
f
.
l
e
v
e
l
0
_
r
o
u
t
e
.
g
e
t
(
p
r
o
g
r
e
s
s
.
i
n
d
e
x
 
+
 
1
)
;
 
 
 
 
 
 
 
 
i
f
 
n
e
x
t
 
=
=
 
S
o
m
e
(
&
s
e
l
f
.
l
e
v
e
l
0
_
z
o
n
e
s
.
z
o
n
e
_
a
t
(
c
e
l
l
.
0
,
 
c
e
l
l
.
1
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
*
p
r
o
g
r
e
s
s
 
=
 
R
o
u
t
e
P
r
o
g
r
e
s
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
d
e
x
:
 
p
r
o
g
r
e
s
s
.
i
n
d
e
x
 
+
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
,
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
T
h
e
 
d
i
r
e
c
t
i
o
n
 
t
i
e
b
r
e
a
k
s
 
`
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
`
 
a
d
d
s
 
t
o
 
e
a
c
h
 
c
o
m
p
a
s
s
 
e
d
g
e
 
(
`
F
A
D
D
`
/
/
/
 
a
t
 
`
0
x
0
0
4
2
9
F
9
6
`
)
:
 
t
h
e
 
b
i
n
a
r
y
3
2
 
t
a
b
l
e
 
a
t
 
`
0
x
0
0
8
1
8
7
2
C
`
,
 
a
b
o
u
t
 
0
.
0
0
1
 
t
o
 
0
.
0
0
8
.
/
/
/
 
C
a
r
d
i
n
a
l
s
 
g
e
t
 
l
o
w
e
r
 
v
a
l
u
e
s
 
t
h
a
n
 
d
i
a
g
o
n
a
l
s
,
 
w
h
i
c
h
 
s
t
o
p
s
 
p
a
t
h
 
o
s
c
i
l
l
a
t
i
o
n
/
/
/
 
w
h
e
n
 
s
e
v
e
r
a
l
 
r
o
u
t
e
s
 
t
i
e
.
 
I
n
d
e
x
 
o
r
d
e
r
 
m
a
t
c
h
e
s
 
[
`
D
I
R
E
C
T
I
O
N
_
D
E
L
T
A
S
`
]
:
 
N
,
 
N
E
,
 
E
,
 
S
E
,
/
/
/
 
S
,
 
S
W
,
 
W
,
 
N
W
.
c
o
n
s
t
 
D
I
R
_
T
I
E
B
R
E
A
K
:
 
[
f
3
2
;
 
8
]
 
=
 
[
 
 
 
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
a
8
3
_
1
2
6
f
)
,
 
/
/
 
N
 
 
 
≈
0
.
0
0
1
 
 
 
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
b
a
3
_
d
7
0
a
)
,
 
/
/
 
N
E
 
 
≈
0
.
0
0
5
 
 
 
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
b
0
3
_
1
2
6
f
)
,
 
/
/
 
E
 
 
 
≈
0
.
0
0
2
 
 
 
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
b
c
4
_
9
b
a
6
)
,
 
/
/
 
S
E
 
 
≈
0
.
0
0
6
 
 
 
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
b
4
4
_
9
b
a
6
)
,
 
/
/
 
S
 
 
 
≈
0
.
0
0
3
 
 
 
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
b
e
5
_
6
0
4
2
)
,
 
/
/
 
S
W
 
 
≈
0
.
0
0
7
 
 
 
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
b
8
3
_
1
2
6
f
)
,
 
/
/
 
W
 
 
 
≈
0
.
0
0
4
 
 
 
 
f
3
2
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
c
0
3
_
1
2
6
f
)
,
 
/
/
 
N
W
 
 
≈
0
.
0
0
8
]
;
/
/
/
 
T
h
e
 
d
o
u
b
l
e
 
t
h
e
 
c
l
o
s
e
d
-
c
a
n
d
i
d
a
t
e
 
t
e
s
t
 
a
d
d
s
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
g
 
(
`
F
A
D
D
`
 
a
t
/
/
/
 
`
0
x
0
0
4
2
9
E
E
C
`
,
 
c
o
n
s
t
a
n
t
 
`
0
x
0
0
7
E
3
7
C
0
`
)
:
 
1
.
0
0
9
.
c
o
n
s
t
 
C
L
O
S
E
D
_
R
E
T
R
Y
_
M
A
R
G
I
N
:
 
N
a
t
i
v
e
F
6
4
B
i
t
s
 
=
 
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
0
x
3
f
f
0
_
2
4
d
d
_
2
f
1
a
_
9
f
b
e
)
;
/
/
/
 
A
 
c
o
m
p
a
s
s
 
e
d
g
e
'
s
 
c
o
s
t
 
(
`
0
x
0
0
4
2
9
F
8
A
.
.
0
x
0
0
4
2
9
F
9
D
`
)
:
 
t
h
e
 
c
l
a
s
s
'
s
/
/
/
 
`
A
S
t
a
r
_
c
o
m
p
u
t
e
_
e
d
g
e
_
c
o
s
t
`
 
(
`
0
x
0
0
4
2
9
8
3
0
`
)
 
c
o
s
t
,
 
a
n
 
e
x
a
c
t
 
s
m
a
l
l
 
i
n
t
e
g
e
r
/
/
/
 
(
c
l
a
s
s
 
b
a
s
e
,
 
c
o
d
e
-
2
 
o
v
e
r
r
i
d
e
,
 
×
4
 
m
a
r
k
e
r
)
,
 
t
i
m
e
s
 
`
P
a
t
h
f
i
n
d
e
r
C
l
a
s
s
+
0
x
0
4
`
/
/
/
 
p
l
u
s
 
t
h
e
 
d
i
r
e
c
t
i
o
n
'
s
 
t
i
e
b
r
e
a
k
,
 
s
t
o
r
e
d
 
a
s
 
b
i
n
a
r
y
3
2
.
 
`
+
0
x
0
4
`
 
i
s
 
t
h
e
/
/
/
 
c
o
n
s
t
r
u
c
t
o
r
'
s
 
1
.
0
 
(
`
0
x
0
0
4
2
A
6
E
B
`
)
,
 
w
i
t
h
 
n
o
 
o
t
h
e
r
 
w
r
i
t
e
r
,
 
s
o
 
i
t
s
 
`
F
M
U
L
`
/
/
/
 
c
h
a
n
g
e
s
 
n
o
t
h
i
n
g
.
 
N
a
t
i
v
e
 
c
o
n
t
r
o
l
s
:
 
a
s
t
a
r
_
s
t
r
u
c
t
u
r
a
l
_
h
e
i
g
h
t
.
j
s
o
n
/
/
/
 
`
e
d
g
e
_
c
o
s
t
s
`
.
f
n
 
c
o
m
p
a
s
s
_
e
d
g
e
_
c
o
s
t
(
c
o
s
t
:
 
i
3
2
,
 
d
i
r
e
c
t
i
o
n
:
 
u
s
i
z
e
)
 
-
>
 
f
3
2
 
{
 
 
 
 
c
h
o
p
_
s
u
m
_
f
3
2
(
c
o
s
t
 
a
s
 
f
3
2
,
 
D
I
R
_
T
I
E
B
R
E
A
K
[
d
i
r
e
c
t
i
o
n
]
)
}
/
/
/
 
A
 
n
o
d
e
'
s
 
g
 
a
n
d
 
f
 
(
`
A
S
t
a
r
_
c
r
e
a
t
e
_
n
o
d
e
 
@
 
0
x
0
0
4
2
A
4
6
0
`
)
:
 
g
 
a
d
d
s
 
t
h
e
 
e
d
g
e
 
t
o
/
/
/
 
t
h
e
 
p
a
r
e
n
t
'
s
 
g
 
(
`
0
x
0
0
4
2
A
5
2
9
.
.
0
x
0
0
4
2
A
5
3
0
`
)
 
a
n
d
 
f
 
a
d
d
s
 
g
 
t
o
 
t
h
e
 
h
e
u
r
i
s
t
i
c
/
/
/
 
(
`
0
x
0
0
4
2
A
5
9
0
.
.
0
x
0
0
4
2
A
5
9
E
`
)
,
 
e
a
c
h
 
s
t
o
r
e
d
 
a
s
 
b
i
n
a
r
y
3
2
.
 
N
a
t
i
v
e
 
c
o
n
t
r
o
l
s
:
/
/
/
 
a
s
t
a
r
_
s
t
r
u
c
t
u
r
a
l
_
h
e
i
g
h
t
.
j
s
o
n
 
`
n
o
d
e
_
c
o
s
t
s
`
.
f
n
 
n
o
d
e
_
c
o
s
t
s
(
p
a
r
e
n
t
_
g
:
 
f
3
2
,
 
e
d
g
e
:
 
f
3
2
,
 
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
g
o
a
l
:
 
(
u
1
6
,
 
u
1
6
)
)
 
-
>
 
(
f
3
2
,
 
f
3
2
)
 
{
 
 
 
 
l
e
t
 
g
 
=
 
c
h
o
p
_
s
u
m
_
f
3
2
(
e
d
g
e
,
 
p
a
r
e
n
t
_
g
)
;
 
 
 
 
(
g
,
 
c
h
o
p
_
s
u
m
_
f
3
2
(
h
e
u
r
i
s
t
i
c
(
c
e
l
l
,
 
g
o
a
l
)
,
 
g
)
)
}
/
/
/
 
T
h
e
 
o
p
e
n
 
l
i
s
t
'
s
 
o
r
d
e
r
:
 
`
F
C
O
M
P
`
 
o
f
 
t
w
o
 
b
i
n
a
r
y
3
2
 
t
o
t
a
l
s
.
 
N
o
t
h
i
n
g
 
e
l
s
e
 
b
r
e
a
k
s
/
/
/
 
a
 
t
i
e
;
 
e
q
u
a
l
 
t
o
t
a
l
s
 
k
e
e
p
 
t
h
e
i
r
 
p
l
a
c
e
 
i
n
 
t
h
e
 
h
e
a
p
.
f
n
 
c
h
e
a
p
e
r
(
a
:
 
&
A
S
t
a
r
N
o
d
e
,
 
b
:
 
&
A
S
t
a
r
N
o
d
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
a
.
f
_
c
o
s
t
 
<
 
b
.
f
_
c
o
s
t
}
/
/
/
 
A
 
c
l
o
s
e
d
 
c
a
n
d
i
d
a
t
e
 
i
s
 
a
s
k
e
d
 
a
b
o
u
t
 
a
g
a
i
n
 
w
h
e
n
 
t
h
e
 
g
 
i
t
s
 
n
o
d
e
 
w
a
s
 
c
r
e
a
t
e
d
/
/
/
 
w
i
t
h
 
i
s
 
a
t
 
l
e
a
s
t
 
t
h
e
 
c
u
r
r
e
n
t
 
n
o
d
e
'
s
 
g
 
p
l
u
s
 
1
.
0
0
9
,
 
s
u
m
m
e
d
 
o
n
 
t
h
e
 
x
8
7
/
/
/
 
(
`
0
x
0
0
4
2
9
E
E
2
.
.
0
x
0
0
4
2
9
F
3
1
`
)
.
 
N
a
t
i
v
e
 
c
o
n
t
r
o
l
s
:
 
a
s
t
a
r
_
s
t
r
u
c
t
u
r
a
l
_
h
e
i
g
h
t
.
j
s
o
n
/
/
/
 
`
c
l
o
s
e
d
_
r
e
t
r
i
e
s
`
.
f
n
 
c
l
o
s
e
d
_
c
a
n
d
i
d
a
t
e
_
r
e
t
r
i
e
d
(
s
t
o
r
e
d
_
g
:
 
f
3
2
,
 
c
u
r
r
e
n
t
_
g
:
 
f
3
2
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
l
e
t
 
l
o
a
d
 
=
 
|
v
a
l
u
e
:
 
f
3
2
|
 
{
 
 
 
 
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
3
2
(
N
a
t
i
v
e
F
3
2
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
v
a
l
u
e
.
t
o
_
b
i
t
s
(
)
)
)
.
e
x
p
e
c
t
(
"
f
i
n
i
t
e
 
g
"
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
m
a
r
g
i
n
 
=
 
X
8
7
C
h
o
p
5
3
:
:
l
o
a
d
_
f
6
4
(
C
L
O
S
E
D
_
R
E
T
R
Y
_
M
A
R
G
I
N
)
.
e
x
p
e
c
t
(
"
f
i
n
i
t
e
 
m
a
r
g
i
n
"
)
;
 
 
 
 
X
8
7
C
h
o
p
5
3
:
:
c
o
m
p
a
r
e
(
l
o
a
d
(
s
t
o
r
e
d
_
g
)
,
 
X
8
7
C
h
o
p
5
3
:
:
a
d
d
(
l
o
a
d
(
c
u
r
r
e
n
t
_
g
)
,
 
m
a
r
g
i
n
)
)
 
!
=
 
X
8
7
O
r
d
e
r
i
n
g
:
:
L
e
s
s
}
/
/
/
 
T
h
e
 
n
o
d
e
 
a
n
 
e
x
p
a
n
s
i
o
n
 
m
a
k
e
s
 
i
s
 
h
e
l
d
 
w
h
i
l
e
 
i
t
 
i
s
 
t
h
e
 
c
h
e
a
p
e
s
t
 
s
o
 
f
a
r
;
 
a
/
/
/
 
c
h
e
a
p
e
r
 
o
n
e
 
t
a
k
e
s
 
i
t
s
 
p
l
a
c
e
 
a
n
d
 
s
e
n
d
s
 
i
t
 
t
o
 
t
h
e
 
o
p
e
n
 
l
i
s
t
/
/
/
 
(
`
0
x
0
0
4
2
A
0
3
7
.
.
0
x
0
0
4
2
A
0
C
B
`
,
 
t
h
e
 
h
e
l
d
 
c
h
i
l
d
 
a
t
 
`
[
E
S
P
+
0
x
1
C
]
`
)
.
f
n
 
o
f
f
e
r
_
c
h
i
l
d
(
h
e
l
d
:
 
&
m
u
t
 
O
p
t
i
o
n
<
A
S
t
a
r
N
o
d
e
>
,
 
o
p
e
n
:
 
&
m
u
t
 
O
p
e
n
L
i
s
t
,
 
c
h
i
l
d
:
 
A
S
t
a
r
N
o
d
e
)
 
{
 
 
 
 
m
a
t
c
h
 
h
e
l
d
 
{
 
 
 
 
 
 
 
 
S
o
m
e
(
b
e
s
t
)
 
i
f
 
c
h
i
l
d
.
f
_
c
o
s
t
 
<
 
b
e
s
t
.
f
_
c
o
s
t
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
p
e
n
.
p
u
s
h
(
s
t
d
:
:
m
e
m
:
:
r
e
p
l
a
c
e
(
b
e
s
t
,
 
c
h
i
l
d
)
,
 
c
h
e
a
p
e
r
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
o
m
e
(
_
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
p
e
n
.
p
u
s
h
(
c
h
i
l
d
,
 
c
h
e
a
p
e
r
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
*
h
e
l
d
 
=
 
S
o
m
e
(
c
h
i
l
d
)
,
 
 
 
 
}
}
/
/
/
 
T
h
e
 
n
e
x
t
 
n
o
d
e
 
t
o
 
e
x
p
a
n
d
 
(
`
0
x
0
0
4
2
A
1
B
3
.
.
0
x
0
0
4
2
A
3
B
5
`
)
:
 
t
h
e
 
h
e
l
d
 
c
h
i
l
d
,
 
u
n
l
e
s
s
/
/
/
 
t
h
e
 
o
p
e
n
 
l
i
s
t
'
s
 
r
o
o
t
 
c
o
s
t
s
 
n
o
 
m
o
r
e
,
 
w
h
i
c
h
 
t
h
e
n
 
g
i
v
e
s
 
w
a
y
 
t
o
 
i
t
.
f
n
 
n
e
x
t
_
n
o
d
e
(
h
e
l
d
:
 
O
p
t
i
o
n
<
A
S
t
a
r
N
o
d
e
>
,
 
o
p
e
n
:
 
&
m
u
t
 
O
p
e
n
L
i
s
t
)
 
-
>
 
O
p
t
i
o
n
<
A
S
t
a
r
N
o
d
e
>
 
{
 
 
 
 
m
a
t
c
h
 
h
e
l
d
 
{
 
 
 
 
 
 
 
 
S
o
m
e
(
b
e
s
t
)
 
=
>
 
m
a
t
c
h
 
o
p
e
n
.
f
i
r
s
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
r
o
o
t
)
 
i
f
 
r
o
o
t
.
f
_
c
o
s
t
 
<
=
 
b
e
s
t
.
f
_
c
o
s
t
 
=
>
 
S
o
m
e
(
o
p
e
n
.
r
e
p
l
a
c
e
_
f
i
r
s
t
(
b
e
s
t
,
 
c
h
e
a
p
e
r
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
_
 
=
>
 
S
o
m
e
(
b
e
s
t
)
,
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
o
p
e
n
.
p
o
p
(
c
h
e
a
p
e
r
)
,
 
 
 
 
}
}
/
/
/
 
T
h
r
e
s
h
o
l
d
 
f
o
r
 
g
r
o
u
n
d
 
v
s
 
b
r
i
d
g
e
 
c
l
o
s
e
d
-
l
i
s
t
 
s
e
l
e
c
t
i
o
n
.
/
/
/
 
B
i
n
a
r
y
:
 
`
a
b
s
(
p
a
t
h
_
h
e
i
g
h
t
 
-
 
c
e
l
l
.
h
e
i
g
h
t
_
l
e
v
e
l
)
 
<
 
2
`
,
 
t
h
e
 
`
C
M
P
 
E
A
X
,
0
x
1
`
 
a
t
/
/
/
 
`
0
x
0
0
4
2
9
E
7
5
`
 
i
n
s
i
d
e
 
t
h
e
 
l
a
y
e
r
-
f
l
a
g
 
b
l
o
c
k
 
t
h
a
t
 
s
t
a
r
t
s
 
a
t
 
`
0
x
0
0
4
2
9
E
5
4
`
.
c
o
n
s
t
 
B
R
I
D
G
E
_
H
E
I
G
H
T
_
T
H
R
E
S
H
O
L
D
:
 
u
1
6
 
=
 
2
;
/
/
/
 
E
n
c
o
d
e
 
s
o
u
r
c
e
 
c
e
l
l
 
i
n
d
e
x
 
+
 
b
r
i
d
g
e
 
f
l
a
g
 
i
n
t
o
 
c
a
m
e
_
f
r
o
m
 
v
a
l
u
e
.
/
/
/
 
T
h
e
 
e
x
p
e
r
i
m
e
n
t
a
l
 
1
0
2
4
-
s
q
u
a
r
e
 
g
r
i
d
 
s
t
i
l
l
 
f
i
t
s
 
b
e
l
o
w
 
b
i
t
 
2
0
 
(
i
n
d
e
x
 
<
=
 
0
x
F
F
F
F
F
)
.
c
o
n
s
t
 
C
A
M
E
_
F
R
O
M
_
B
R
I
D
G
E
:
 
u
3
2
 
=
 
1
 
<
<
 
2
0
;
/
/
/
 
A
S
t
a
r
4
2
9
E
5
4
 
s
e
l
e
c
t
s
 
i
t
s
 
c
l
o
s
e
d
 
l
i
s
t
 
f
r
o
m
 
t
h
e
 
c
a
n
d
i
d
a
t
e
'
s
 
r
a
w
0
x
1
0
0
 
a
n
d
/
/
/
 
t
h
e
 
C
U
R
R
E
N
T
 
s
i
g
n
e
d
 
p
a
t
h
 
h
e
i
g
h
t
,
 
b
e
f
o
r
e
 
c
a
l
l
i
n
g
 
F
o
o
t
+
1
A
C
.
 
W
a
l
k
a
b
i
l
i
t
y
 
i
s
 
a
/
/
/
 
d
i
f
f
e
r
e
n
t
 
d
e
r
i
v
e
d
 
f
i
e
l
d
 
a
n
d
 
m
u
s
t
 
n
o
t
 
t
u
r
n
 
a
n
 
u
n
f
l
a
g
g
e
d
 
r
a
m
p
 
i
n
t
o
 
a
 
d
e
c
k
.
f
n
 
i
s
_
a
t
_
b
r
i
d
g
e
_
l
e
v
e
l
(
p
a
t
h
_
h
e
i
g
h
t
:
 
i
1
6
,
 
c
e
l
l
:
 
&
P
a
t
h
C
e
l
l
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
s
e
l
e
c
t
s
_
b
r
i
d
g
e
_
l
i
s
t
(
 
 
 
 
 
 
 
 
p
a
t
h
_
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
(
c
e
l
l
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
,
 
c
e
l
l
.
s
i
g
n
e
d
_
l
e
v
e
l
(
)
)
,
 
 
 
 
)
}
/
/
/
 
[
`
i
s
_
a
t
_
b
r
i
d
g
e
_
l
e
v
e
l
`
]
 
f
r
o
m
 
t
h
e
 
c
e
l
l
'
s
 
s
t
r
u
c
t
u
r
a
l
 
f
l
a
g
 
a
n
d
 
s
i
g
n
e
d
 
l
e
v
e
l
.
f
n
 
s
e
l
e
c
t
s
_
b
r
i
d
g
e
_
l
i
s
t
(
p
a
t
h
_
h
e
i
g
h
t
:
 
i
1
6
,
 
(
s
t
r
u
c
t
u
r
a
l
,
 
l
e
v
e
l
)
:
 
(
b
o
o
l
,
 
i
1
6
)
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
s
t
r
u
c
t
u
r
a
l
 
&
&
 
p
a
t
h
_
h
e
i
g
h
t
.
a
b
s
_
d
i
f
f
(
l
e
v
e
l
)
 
>
=
 
B
R
I
D
G
E
_
H
E
I
G
H
T
_
T
H
R
E
S
H
O
L
D
}
f
n
 
i
n
i
t
i
a
l
_
s
e
a
r
c
h
_
h
e
i
g
h
t
s
(
 
 
 
 
s
t
a
r
t
:
 
&
P
a
t
h
C
e
l
l
,
 
 
 
 
s
t
a
r
t
_
l
a
y
e
r
:
 
M
o
v
e
m
e
n
t
L
a
y
e
r
,
 
 
 
 
g
o
a
l
:
 
&
P
a
t
h
C
e
l
l
,
 
 
 
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
s
:
 
[
O
p
t
i
o
n
<
i
1
6
>
;
 
2
]
,
)
 
-
>
 
(
i
1
6
,
 
i
1
6
)
 
{
 
 
 
 
(
 
 
 
 
 
 
 
 
i
f
 
s
t
a
r
t
_
l
a
y
e
r
 
=
=
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
B
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
s
[
0
]
.
u
n
w
r
a
p
_
o
r
_
e
l
s
e
(
|
|
 
s
t
a
r
t
.
s
i
g
n
e
d
_
l
e
v
e
l
(
)
 
+
 
4
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
.
s
i
g
n
e
d
_
l
e
v
e
l
(
)
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
i
f
 
g
o
a
l
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
s
[
1
]
.
u
n
w
r
a
p
_
o
r
_
e
l
s
e
(
|
|
 
g
o
a
l
.
s
i
g
n
e
d
_
l
e
v
e
l
(
)
 
+
 
4
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
g
o
a
l
.
s
i
g
n
e
d
_
l
e
v
e
l
(
)
 
 
 
 
 
 
 
 
}
,
 
 
 
 
)
}
/
/
/
 
O
r
i
g
i
n
a
l
4
2
A
1
8
B
 
c
o
m
p
a
r
e
s
 
t
h
e
 
e
x
p
a
n
d
e
d
 
n
o
d
e
'
s
 
c
u
r
r
e
n
t
 
h
e
i
g
h
t
,
 
n
o
t
 
t
h
e
/
/
/
 
i
n
i
t
i
a
l
 
s
o
u
r
c
e
 
h
e
i
g
h
t
;
 
n
e
g
a
t
i
v
e
 
g
r
o
u
n
d
 
l
e
v
e
l
s
 
a
n
d
 
l
e
v
e
l
1
2
7
+
4
 
s
t
a
y
 
s
i
g
n
e
d
.
f
n
 
b
l
o
c
k
e
d
_
g
o
a
l
_
h
e
i
g
h
t
_
m
a
t
c
h
e
s
(
c
u
r
r
e
n
t
:
 
i
1
6
,
 
g
o
a
l
:
 
i
1
6
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
c
u
r
r
e
n
t
.
a
b
s
_
d
i
f
f
(
g
o
a
l
)
 
<
=
 
1
}
/
/
/
 
O
r
i
g
i
n
a
l
4
2
A
4
6
0
 
c
a
r
r
i
e
s
 
s
i
g
n
e
d
 
C
e
l
l
+
1
1
B
,
 
o
p
t
i
o
n
a
l
l
y
 
p
l
u
s
 
f
o
u
r
,
 
i
n
 
a
 
d
w
o
r
d
.
/
/
/
 
K
e
e
p
 
t
h
a
t
 
w
i
d
e
n
e
d
 
v
a
l
u
e
:
 
r
a
w
1
2
7
 
o
n
 
a
 
d
e
c
k
 
i
s
1
3
1
,
 
n
o
t
 
w
r
a
p
p
e
d
 
i
8
(
-
1
2
5
)
.
p
u
b
(
c
r
a
t
e
)
 
f
n
 
c
o
m
p
u
t
e
_
n
o
d
e
_
h
e
i
g
h
t
(
 
 
 
 
p
a
r
e
n
t
_
h
e
i
g
h
t
:
 
i
1
6
,
 
 
 
 
p
a
r
e
n
t
_
c
e
l
l
:
 
O
p
t
i
o
n
<
&
P
a
t
h
C
e
l
l
>
,
 
 
 
 
n
e
i
g
h
b
o
r
_
c
e
l
l
:
 
&
P
a
t
h
C
e
l
l
,
 
 
 
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
s
:
 
[
O
p
t
i
o
n
<
i
1
6
>
;
 
2
]
,
)
 
-
>
 
i
1
6
 
{
 
 
 
 
l
e
t
 
S
o
m
e
(
p
a
r
e
n
t
_
c
e
l
l
)
 
=
 
p
a
r
e
n
t
_
c
e
l
l
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
p
a
r
e
n
t
_
h
e
i
g
h
t
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
g
r
o
u
n
d
 
=
 
n
e
i
g
h
b
o
r
_
c
e
l
l
.
s
i
g
n
e
d
_
l
e
v
e
l
(
)
;
 
 
 
 
i
f
 
!
n
e
i
g
h
b
o
r
_
c
e
l
l
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
g
r
o
u
n
d
;
 
 
 
 
}
 
 
 
 
l
e
t
 
d
e
c
k
_
h
e
i
g
h
t
 
=
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
s
[
1
]
.
u
n
w
r
a
p
_
o
r
(
g
r
o
u
n
d
 
+
 
4
)
;
 
 
 
 
l
e
t
 
s
o
u
r
c
e
_
i
s
_
d
e
c
k
 
=
 
p
a
r
e
n
t
_
c
e
l
l
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
 
 
 
 
 
 
 
 
&
&
 
p
a
r
e
n
t
_
h
e
i
g
h
t
 
=
=
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
s
[
0
]
.
u
n
w
r
a
p
_
o
r
_
e
l
s
e
(
|
|
 
p
a
r
e
n
t
_
c
e
l
l
.
s
i
g
n
e
d
_
l
e
v
e
l
(
)
 
+
 
4
)
;
 
 
 
 
l
e
t
 
u
s
e
_
d
e
c
k
 
=
 
i
f
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
s
[
1
]
.
i
s
_
s
o
m
e
(
)
 
{
 
 
 
 
 
 
 
 
p
a
r
e
n
t
_
h
e
i
g
h
t
 
=
=
 
d
e
c
k
_
h
e
i
g
h
t
 
&
&
 
(
!
p
a
r
e
n
t
_
c
e
l
l
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
 
|
|
 
s
o
u
r
c
e
_
i
s
_
d
e
c
k
)
 
 
 
 
}
 
e
l
s
e
 
i
f
 
p
a
r
e
n
t
_
c
e
l
l
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
 
{
 
 
 
 
 
 
 
 
s
o
u
r
c
e
_
i
s
_
d
e
c
k
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
(
2
.
.
=
4
)
.
c
o
n
t
a
i
n
s
(
&
(
p
a
r
e
n
t
_
h
e
i
g
h
t
 
-
 
g
r
o
u
n
d
)
)
 
 
 
 
}
;
 
 
 
 
i
f
 
u
s
e
_
d
e
c
k
 
{
 
d
e
c
k
_
h
e
i
g
h
t
 
}
 
e
l
s
e
 
{
 
g
r
o
u
n
d
 
}
}
f
n
 
e
n
c
o
d
e
_
f
r
o
m
(
c
e
l
l
_
i
d
x
:
 
u
s
i
z
e
,
 
o
n
_
b
r
i
d
g
e
:
 
b
o
o
l
)
 
-
>
 
u
3
2
 
{
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
!
(
c
e
l
l
_
i
d
x
 
<
 
C
A
M
E
_
F
R
O
M
_
B
R
I
D
G
E
 
a
s
 
u
s
i
z
e
)
;
 
 
 
 
c
e
l
l
_
i
d
x
 
a
s
 
u
3
2
 
|
 
i
f
 
o
n
_
b
r
i
d
g
e
 
{
 
C
A
M
E
_
F
R
O
M
_
B
R
I
D
G
E
 
}
 
e
l
s
e
 
{
 
0
 
}
}
f
n
 
d
e
c
o
d
e
_
f
r
o
m
(
v
a
l
u
e
:
 
u
3
2
)
 
-
>
 
(
u
s
i
z
e
,
 
b
o
o
l
)
 
{
 
 
 
 
(
 
 
 
 
 
 
 
 
(
v
a
l
u
e
 
&
 
!
C
A
M
E
_
F
R
O
M
_
B
R
I
D
G
E
)
 
a
s
 
u
s
i
z
e
,
 
 
 
 
 
 
 
 
v
a
l
u
e
 
&
 
C
A
M
E
_
F
R
O
M
_
B
R
I
D
G
E
 
!
=
 
0
,
 
 
 
 
)
}
/
/
/
 
g
a
m
e
m
d
 
t
e
s
t
s
 
t
h
e
 
a
c
t
u
a
l
 
C
e
l
l
 
p
o
i
n
t
e
r
 
(
`
0
x
0
0
4
2
9
E
1
9
.
.
0
x
0
0
4
2
9
E
2
1
`
)
 
b
e
f
o
r
e
/
/
/
 
i
t
s
 
l
a
y
e
r
,
 
z
o
n
e
 
a
n
d
 
+
1
A
C
 
t
e
s
t
s
,
 
f
o
r
 
c
o
m
p
a
s
s
 
a
n
d
 
t
u
b
e
 
c
a
n
d
i
d
a
t
e
s
 
a
l
i
k
e
;
/
/
/
 
`
a
s
t
a
r
_
s
e
a
r
c
h
`
 
a
s
k
s
 
i
t
s
 
c
l
o
s
e
d
 
l
i
s
t
s
 
f
i
r
s
t
.
 
T
h
i
s
 
l
o
o
k
u
p
 
m
u
s
t
 
n
o
t
 
s
t
a
m
p
 
t
h
e
/
/
/
 
s
h
a
r
e
d
 
D
u
m
m
y
.
 
N
a
t
i
v
e
 
c
o
n
t
r
o
l
s
:
 
a
s
t
a
r
_
s
t
r
u
c
t
u
r
a
l
_
h
e
i
g
h
t
.
j
s
o
n
.
 
A
 
c
o
m
p
a
s
s
/
/
/
 
n
e
i
g
h
b
o
u
r
 
o
f
 
a
n
 
i
n
t
e
r
i
o
r
 
c
e
l
l
 
(
[
`
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
:
:
i
n
t
e
r
i
o
r
_
c
e
l
l
s
`
]
)
 
i
s
/
/
/
 
a
l
l
o
c
a
t
e
d
,
 
s
o
 
t
h
e
 
s
e
a
r
c
h
 
s
k
i
p
s
 
t
h
e
 
t
e
s
t
 
f
o
r
 
i
t
.
f
n
 
s
e
a
r
c
h
_
c
e
l
l
_
a
l
l
o
c
a
t
e
d
(
t
e
r
r
a
i
n
:
 
O
p
t
i
o
n
<
&
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
>
,
 
c
o
o
r
d
:
 
(
u
1
6
,
 
u
1
6
)
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
t
e
r
r
a
i
n
.
i
s
_
n
o
n
e
_
o
r
(
|
t
e
r
r
a
i
n
|
 
{
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
t
i
v
e
_
f
i
x
e
d
_
c
e
l
l
_
i
n
d
e
x
(
c
o
o
r
d
.
0
 
a
s
 
i
1
6
,
 
c
o
o
r
d
.
1
 
a
s
 
i
1
6
)
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
s
o
m
e
(
)
 
 
 
 
}
)
}
/
/
/
 
T
h
e
 
f
i
r
s
t
 
t
e
s
t
 
a
n
 
e
x
p
a
n
s
i
o
n
 
o
f
 
`
c
e
l
l
`
 
a
t
 
p
a
t
h
 
`
h
e
i
g
h
t
`
 
m
a
k
e
s
 
o
f
 
i
t
s
/
/
/
 
n
e
i
g
h
b
o
u
r
 
o
n
e
 
`
d
i
r
e
c
t
i
o
n
`
 
a
w
a
y
:
 
w
h
e
t
h
e
r
 
i
t
 
a
s
k
s
 
a
b
o
u
t
 
i
t
 
a
t
 
a
l
l
,
 
a
n
d
/
/
/
 
w
h
e
t
h
e
r
 
i
t
s
 
b
r
i
d
g
e
 
c
l
o
s
e
d
 
l
i
s
t
 
i
s
 
t
h
e
 
o
n
e
 
s
e
l
e
c
t
e
d
.
 
C
l
o
s
e
d
-
l
i
s
t
 
s
e
l
e
c
t
i
o
n
/
/
/
 
(
`
0
x
0
0
4
2
9
E
5
4
`
)
 
c
o
m
p
a
r
e
s
 
t
h
e
 
C
U
R
R
E
N
T
 
n
o
d
e
'
s
 
h
e
i
g
h
t
 
w
i
t
h
 
t
h
e
 
c
a
n
d
i
d
a
t
e
/
/
/
 
(
[
`
P
a
t
h
G
r
i
d
:
:
s
e
l
e
c
t
s
_
b
r
i
d
g
e
_
l
i
s
t
_
a
t
`
]
)
;
 
F
o
o
t
+
1
A
C
'
s
 
o
w
n
 
`
0
x
0
0
4
D
9
C
6
0
`
 
l
i
s
t
/
/
/
 
c
h
o
i
c
e
 
s
t
a
y
s
 
l
o
c
a
l
 
t
o
 
t
h
e
 
c
l
a
s
s
.
 
A
 
n
e
i
g
h
b
o
u
r
 
o
f
f
 
t
h
e
 
g
r
i
d
 
i
s
 
p
a
s
s
e
d
 
o
v
e
r
,
/
/
/
 
a
n
d
 
s
o
 
i
s
 
o
n
e
 
c
l
o
s
e
d
 
i
n
 
i
t
s
 
s
e
l
e
c
t
e
d
 
l
i
s
t
 
u
n
l
e
s
s
 
i
t
 
i
s
 
t
h
e
 
g
o
a
l
:
 
s
u
c
h
 
a
/
/
/
 
c
e
l
l
 
n
e
v
e
r
 
g
e
t
s
 
a
 
n
o
d
e
 
o
r
 
e
n
d
s
 
t
h
e
 
r
o
u
t
e
 
h
e
r
e
 
(
t
h
e
 
r
e
t
r
y
 
b
e
l
o
w
 
o
n
l
y
/
/
/
 
r
e
-
a
s
k
s
 
g
a
m
e
m
d
'
s
 
c
l
a
s
s
 
a
n
d
 
e
d
g
e
 
c
o
s
t
,
 
a
 
r
e
c
o
r
d
e
d
 
r
e
s
i
d
u
a
l
)
,
 
a
n
d
 
e
v
e
r
y
/
/
/
 
t
e
s
t
 
g
a
m
e
m
d
 
m
a
k
e
s
 
b
e
f
o
r
e
 
i
t
s
 
c
l
o
s
e
d
 
t
e
s
t
 
o
n
l
y
 
p
a
s
s
e
s
 
a
 
c
a
n
d
i
d
a
t
e
 
o
v
e
r
.
#
[
i
n
l
i
n
e
(
a
l
w
a
y
s
)
]
f
n
 
n
e
i
g
h
b
o
u
r
_
t
e
s
t
(
 
 
 
 
g
r
i
d
:
 
&
P
a
t
h
G
r
i
d
,
 
 
 
 
g
r
o
u
n
d
:
 
&
C
l
o
s
e
d
L
a
y
e
r
,
 
 
 
 
b
r
i
d
g
e
:
 
&
C
l
o
s
e
d
L
a
y
e
r
,
 
 
 
 
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
d
i
r
e
c
t
i
o
n
:
 
u
s
i
z
e
,
 
 
 
 
h
e
i
g
h
t
:
 
i
1
6
,
 
 
 
 
g
o
a
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
t
e
r
r
a
i
n
:
 
O
p
t
i
o
n
<
&
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
>
,
)
 
-
>
 
(
b
o
o
l
,
 
b
o
o
l
)
 
{
 
 
 
 
l
e
t
 
(
d
x
,
 
d
y
)
 
=
 
D
I
R
E
C
T
I
O
N
_
D
E
L
T
A
S
[
d
i
r
e
c
t
i
o
n
]
;
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
(
i
3
2
:
:
f
r
o
m
(
c
e
l
l
.
0
)
 
+
 
d
x
,
 
i
3
2
:
:
f
r
o
m
(
c
e
l
l
.
1
)
 
+
 
d
y
)
;
 
 
 
 
l
e
t
 
w
i
d
t
h
 
=
 
i
3
2
:
:
f
r
o
m
(
g
r
i
d
.
w
i
d
t
h
(
)
)
;
 
 
 
 
l
e
t
 
i
n
s
i
d
e
 
=
 
(
x
 
>
=
 
0
)
 
&
 
(
y
 
>
=
 
0
)
 
&
 
(
x
 
<
 
w
i
d
t
h
)
 
&
 
(
y
 
<
 
i
3
2
:
:
f
r
o
m
(
g
r
i
d
.
h
e
i
g
h
t
(
)
)
)
;
 
 
 
 
/
/
 
O
f
f
 
t
h
e
 
g
r
i
d
,
 
t
h
e
 
b
i
t
s
 
r
e
a
d
 
a
r
e
 
t
h
e
 
e
x
p
a
n
d
e
d
 
c
e
l
l
'
s
,
 
a
n
d
 
u
n
u
s
e
d
.
 
 
 
 
l
e
t
 
i
n
d
e
x
 
=
 
i
f
 
i
n
s
i
d
e
 
{
 
 
 
 
 
 
 
 
y
 
*
 
w
i
d
t
h
 
+
 
x
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
i
3
2
:
:
f
r
o
m
(
c
e
l
l
.
1
)
 
*
 
w
i
d
t
h
 
+
 
i
3
2
:
:
f
r
o
m
(
c
e
l
l
.
0
)
 
 
 
 
}
 
a
s
 
u
s
i
z
e
;
 
 
 
 
/
/
 
B
o
t
h
 
l
i
s
t
s
'
 
b
i
t
s
 
a
r
e
 
r
e
a
d
 
b
e
f
o
r
e
 
t
h
e
 
c
h
o
i
c
e
 
i
s
 
k
n
o
w
n
,
 
s
o
 
n
e
i
t
h
e
r
 
r
e
a
d
 
 
 
 
/
/
 
w
a
i
t
s
 
o
n
 
t
h
e
 
p
l
a
n
e
s
 
t
h
a
t
 
m
a
k
e
 
i
t
.
 
 
 
 
l
e
t
 
g
r
o
u
n
d
_
c
l
o
s
e
d
 
=
 
g
r
o
u
n
d
.
c
o
n
t
a
i
n
s
(
i
n
d
e
x
)
;
 
 
 
 
l
e
t
 
b
r
i
d
g
e
_
c
l
o
s
e
d
 
=
 
b
r
i
d
g
e
.
c
o
n
t
a
i
n
s
(
i
n
d
e
x
)
;
 
 
 
 
l
e
t
 
u
s
e
_
b
r
i
d
g
e
 
=
 
g
r
i
d
.
s
e
l
e
c
t
s
_
b
r
i
d
g
e
_
l
i
s
t
_
a
t
(
 
 
 
 
 
 
 
 
i
n
d
e
x
,
 
 
 
 
 
 
 
 
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
i
f
 
i
n
s
i
d
e
 
{
 
t
e
r
r
a
i
n
 
}
 
e
l
s
e
 
{
 
N
o
n
e
 
}
,
 
 
 
 
 
 
 
 
(
x
 
a
s
 
u
1
6
,
 
y
 
a
s
 
u
1
6
)
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
c
l
o
s
e
d
 
=
 
i
f
 
u
s
e
_
b
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
c
l
o
s
e
d
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
c
l
o
s
e
d
 
 
 
 
}
;
 
 
 
 
l
e
t
 
i
s
_
g
o
a
l
 
=
 
(
x
,
 
y
)
 
=
=
 
(
i
3
2
:
:
f
r
o
m
(
g
o
a
l
.
0
)
,
 
i
3
2
:
:
f
r
o
m
(
g
o
a
l
.
1
)
)
;
 
 
 
 
(
i
n
s
i
d
e
 
&
 
(
!
c
l
o
s
e
d
 
|
 
i
s
_
g
o
a
l
)
,
 
u
s
e
_
b
r
i
d
g
e
)
}
/
/
/
 
[
`
n
e
i
g
h
b
o
u
r
_
t
e
s
t
`
]
 
o
f
 
e
v
e
r
y
 
d
i
r
e
c
t
i
o
n
,
 
a
s
 
b
i
t
s
 
b
y
 
d
i
r
e
c
t
i
o
n
/
/
/
 
(
[
`
D
I
R
E
C
T
I
O
N
_
D
E
L
T
A
S
`
]
)
:
 
t
h
e
 
n
e
i
g
h
b
o
u
r
s
 
t
h
e
 
e
x
p
a
n
s
i
o
n
 
a
s
k
s
 
a
b
o
u
t
,
 
a
n
d
 
t
h
o
s
e
/
/
/
 
w
h
o
s
e
 
b
r
i
d
g
e
 
c
l
o
s
e
d
 
l
i
s
t
 
i
s
 
s
e
l
e
c
t
e
d
.
#
[
i
n
l
i
n
e
(
a
l
w
a
y
s
)
]
f
n
 
e
x
p
a
n
s
i
o
n
_
n
e
i
g
h
b
o
u
r
s
(
 
 
 
 
g
r
i
d
:
 
&
P
a
t
h
G
r
i
d
,
 
 
 
 
g
r
o
u
n
d
:
 
&
C
l
o
s
e
d
L
a
y
e
r
,
 
 
 
 
b
r
i
d
g
e
:
 
&
C
l
o
s
e
d
L
a
y
e
r
,
 
 
 
 
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
h
e
i
g
h
t
:
 
i
1
6
,
 
 
 
 
g
o
a
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
t
e
r
r
a
i
n
:
 
O
p
t
i
o
n
<
&
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
>
,
)
 
-
>
 
(
u
8
,
 
u
8
)
 
{
 
 
 
 
l
e
t
 
m
u
t
 
a
s
k
e
d
 
=
 
0
;
 
 
 
 
l
e
t
 
m
u
t
 
b
r
i
d
g
e
_
l
i
s
t
s
 
=
 
0
;
 
 
 
 
f
o
r
 
d
i
r
e
c
t
i
o
n
 
i
n
 
0
.
.
D
I
R
E
C
T
I
O
N
_
D
E
L
T
A
S
.
l
e
n
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
a
s
k
,
 
u
s
e
_
b
r
i
d
g
e
)
 
=
 
 
 
 
 
 
 
 
 
 
 
 
n
e
i
g
h
b
o
u
r
_
t
e
s
t
(
g
r
i
d
,
 
g
r
o
u
n
d
,
 
b
r
i
d
g
e
,
 
c
e
l
l
,
 
d
i
r
e
c
t
i
o
n
,
 
h
e
i
g
h
t
,
 
g
o
a
l
,
 
t
e
r
r
a
i
n
)
;
 
 
 
 
 
 
 
 
a
s
k
e
d
 
|
=
 
u
8
:
:
f
r
o
m
(
a
s
k
)
 
<
<
 
d
i
r
e
c
t
i
o
n
;
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
l
i
s
t
s
 
|
=
 
u
8
:
:
f
r
o
m
(
u
s
e
_
b
r
i
d
g
e
)
 
<
<
 
d
i
r
e
c
t
i
o
n
;
 
 
 
 
}
 
 
 
 
(
a
s
k
e
d
,
 
b
r
i
d
g
e
_
l
i
s
t
s
)
}
/
/
/
 
C
o
n
f
i
g
u
r
a
t
i
o
n
 
f
o
r
 
t
h
e
 
u
n
i
f
i
e
d
 
A
*
 
s
e
a
r
c
h
.
p
u
b
 
s
t
r
u
c
t
 
A
S
t
a
r
O
p
t
i
o
n
s
<
'
a
>
 
{
 
 
 
 
/
/
/
 
T
h
e
 
F
o
o
t
'
s
 
`
+
0
x
1
A
C
`
 
(
`
0
x
0
0
4
2
9
F
5
4
`
)
:
 
t
h
e
 
o
n
l
y
 
t
e
r
r
a
i
n
 
a
n
d
 
o
b
j
e
c
t
 
 
 
 
/
/
/
 
a
d
m
i
s
s
i
o
n
 
v
e
r
d
i
c
t
,
 
a
n
d
 
t
h
e
 
e
d
g
e
'
s
 
c
o
s
t
 
c
l
a
s
s
.
 
 
 
 
p
u
b
 
f
o
o
t
_
e
n
t
r
y
:
 
&
'
a
 
d
y
n
 
S
e
a
r
c
h
F
o
o
t
E
n
t
r
y
,
 
 
 
 
/
/
/
 
S
e
a
r
c
h
-
s
c
o
p
e
d
 
t
e
m
p
o
r
a
r
y
 
m
a
r
k
e
r
 
o
v
e
r
l
a
y
 
e
q
u
i
v
a
l
e
n
t
 
t
o
 
 
 
 
/
/
/
 
`
C
e
l
l
C
l
a
s
s
+
0
x
1
4
0
 
&
 
0
x
4
0
0
0
0
`
.
 
D
e
s
t
i
n
a
t
i
o
n
 
h
i
t
s
 
m
u
l
t
i
p
l
y
 
n
o
r
m
a
l
 
c
o
m
p
a
s
s
 
 
 
 
/
/
/
 
e
d
g
e
 
c
o
s
t
,
 
b
u
t
 
d
o
 
n
o
t
 
c
h
a
n
g
e
 
w
a
l
k
a
b
i
l
i
t
y
 
o
r
 
p
e
r
s
i
s
t
e
n
t
 
p
a
t
h
g
r
i
d
 
s
t
a
t
e
.
 
 
 
 
/
/
/
 
T
h
e
 
l
i
v
e
 
F
o
o
t
 
s
e
a
r
c
h
 
p
r
e
p
a
r
e
s
 
t
h
i
s
 
t
h
r
o
u
g
h
 
t
h
e
 
s
h
a
r
e
d
 
 
 
 
/
/
/
 
U
p
d
a
t
e
B
r
i
d
g
e
P
a
s
s
a
b
i
l
i
t
y
 
o
w
n
e
r
 
(
0
x
0
0
4
2
A
C
F
0
,
 
r
e
a
c
h
e
d
 
a
t
 
0
x
0
0
4
2
9
C
1
A
)
 
 
 
 
/
/
/
 
a
f
t
e
r
 
w
r
a
p
p
e
r
/
z
o
n
e
 
a
d
m
i
s
s
i
o
n
.
 
A
*
 
a
n
d
 
b
o
t
h
 
f
i
n
i
s
h
i
n
g
 
p
a
s
s
e
s
 
c
o
n
s
u
m
e
 
 
 
 
/
/
/
 
t
h
e
 
t
r
a
n
s
a
c
t
i
o
n
 
b
e
f
o
r
e
 
i
t
 
i
s
 
d
i
s
c
a
r
d
e
d
 
a
h
e
a
d
 
o
f
 
F
o
o
t
 
M
a
r
k
1
.
 
 
 
 
p
u
b
 
m
a
r
k
e
r
_
o
v
e
r
l
a
y
:
 
O
p
t
i
o
n
<
&
'
a
 
S
e
a
r
c
h
M
a
r
k
e
r
O
v
e
r
l
a
y
>
,
 
 
 
 
/
/
/
 
C
o
d
e
-
2
 
u
r
g
e
n
c
y
 
e
s
c
a
l
a
t
i
o
n
 
(
0
 
=
 
l
o
o
k
-
a
h
e
a
d
 
c
h
a
i
n
 
w
a
l
k
,
 
1
 
=
 
t
r
a
f
f
i
c
 
p
e
n
a
l
t
y
,
 
 
 
 
/
/
/
 
2
 
=
 
r
o
u
t
e
 
a
r
o
u
n
d
)
.
 
M
a
t
c
h
e
s
 
g
a
m
e
m
d
.
e
x
e
 
P
a
t
h
f
i
n
d
e
r
C
l
a
s
s
+
0
x
3
C
.
 
 
 
 
p
u
b
 
u
r
g
e
n
c
y
:
 
u
8
,
 
 
 
 
/
/
/
 
B
i
n
a
r
y
-
s
t
y
l
e
 
h
i
e
r
a
r
c
h
y
 
m
a
r
k
e
r
 
g
a
t
e
.
 
P
r
e
s
e
n
t
 
o
n
l
y
 
w
h
e
n
 
b
l
o
c
k
e
r
-
n
e
i
g
h
b
o
r
 
 
 
 
/
/
/
 
c
o
u
n
t
s
 
a
r
e
 
a
l
s
o
 
a
v
a
i
l
a
b
l
e
 
f
o
r
 
t
h
e
 
s
a
m
e
 
s
e
a
r
c
h
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
h
i
e
r
a
r
c
h
y
_
g
a
t
e
:
 
O
p
t
i
o
n
<
H
i
e
r
a
r
c
h
y
G
a
t
e
<
'
a
>
>
,
 
 
 
 
/
/
/
 
T
h
e
 
m
a
p
'
s
 
c
e
l
l
s
,
 
f
o
r
 
t
h
e
 
a
l
l
o
c
a
t
e
d
-
C
e
l
l
 
t
e
s
t
 
a
n
d
 
T
u
b
e
 
e
d
g
e
s
.
 
 
 
 
p
u
b
 
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
:
 
O
p
t
i
o
n
<
&
'
a
 
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
>
,
    /// The shared goal field of this search's goal cell, when one is given.
    /// VERA-only: gamemd has no such structure, and its search expands every
    /// cell its own tests admit. With a field, the search walks the field's
    /// gradient instead of searching, when the mover may take every cell of
    /// the walk; a cell it refuses sends the search on to the stock one.
    pub field: Option<&'a GoalField>,
}
i
m
p
l
<
'
a
>
 
A
S
t
a
r
O
p
t
i
o
n
s
<
'
a
>
 
{
 
 
 
 
/
/
/
 
A
 
s
e
a
r
c
h
 
a
s
k
i
n
g
 
`
f
o
o
t
_
e
n
t
r
y
`
,
 
w
i
t
h
 
n
o
 
h
i
e
r
a
r
c
h
y
 
g
a
t
e
,
 
m
a
r
k
e
r
s
,
    /// urgency, train flag, map cells or goal field.
 
 
 
 
p
u
b
 
f
n
 
n
e
w
(
f
o
o
t
_
e
n
t
r
y
:
 
&
'
a
 
d
y
n
 
S
e
a
r
c
h
F
o
o
t
E
n
t
r
y
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
o
t
_
e
n
t
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
m
a
r
k
e
r
_
o
v
e
r
l
a
y
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
u
r
g
e
n
c
y
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
h
i
e
r
a
r
c
h
y
_
g
a
t
e
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
:
 
N
o
n
e
,
            field: None,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
C
a
n
d
i
d
a
t
e
 
i
n
p
u
t
 
a
t
 
t
h
e
 
s
h
a
r
e
d
 
F
o
o
t
 
+
1
A
C
 
b
o
u
n
d
a
r
y
.
 
A
*
 
e
x
p
a
n
d
s
 
c
o
p
i
e
d
 
C
e
l
l
/
/
/
 
c
o
o
r
d
i
n
a
t
e
s
;
 
f
i
n
i
s
h
i
n
g
4
2
B
5
A
D
/
4
2
B
F
B
3
/
4
2
C
0
B
7
 
f
o
r
w
a
r
d
s
 
i
t
s
 
r
e
t
a
i
n
e
d
 
C
e
l
l
 
p
o
i
n
t
e
r
.
/
/
/
 
R
e
t
a
i
n
e
d
 
D
u
m
m
y
 
i
d
e
n
t
i
t
y
 
m
u
s
t
 
s
u
r
v
i
v
e
 
n
e
s
t
e
d
 
l
o
o
k
u
p
s
 
c
h
a
n
g
i
n
g
 
i
t
s
 
c
o
o
r
d
i
n
a
t
e
.
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
)
]
p
u
b
 
e
n
u
m
 
S
e
a
r
c
h
E
n
t
r
y
C
a
n
d
i
d
a
t
e
 
{
 
 
 
 
C
o
p
i
e
d
C
o
o
r
d
(
(
u
1
6
,
 
u
1
6
)
)
,
 
 
 
 
R
e
t
a
i
n
e
d
N
a
t
i
v
e
C
e
l
l
(
c
r
a
t
e
:
:
m
a
p
:
:
c
e
l
l
_
i
n
d
e
x
:
:
N
a
t
i
v
e
C
e
l
l
I
d
e
n
t
i
t
y
)
,
}
/
/
/
 
A
r
g
u
m
e
n
t
s
 
s
u
p
p
l
i
e
d
 
b
y
 
A
S
t
a
r
4
2
9
F
3
7
.
.
4
2
9
F
5
4
 
t
o
 
F
o
o
t
 
+
1
A
C
.
 
H
e
i
g
h
t
s
 
a
r
e
 
n
a
t
i
v
e
/
/
/
 
s
i
g
n
e
d
 
C
e
l
l
 
l
e
v
e
l
s
,
 
n
o
t
 
l
e
p
t
o
n
s
.
 
A
*
 
s
u
p
p
l
i
e
s
 
t
h
e
 
e
x
p
a
n
d
e
d
 
p
r
e
v
i
o
u
s
 
C
e
l
l
;
/
/
/
 
n
a
t
i
v
e
 
p
a
t
h
 
f
i
n
i
s
h
i
n
g
 
(
`
4
2
B
5
B
4
`
,
 
`
4
2
B
E
2
0
`
)
 
s
u
p
p
l
i
e
s
 
N
U
L
L
 
i
n
s
t
e
a
d
.
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
)
]
p
u
b
 
s
t
r
u
c
t
 
S
e
a
r
c
h
E
n
t
r
y
Q
u
e
r
y
 
{
 
 
 
 
p
u
b
 
f
r
o
m
:
 
O
p
t
i
o
n
<
(
u
1
6
,
 
u
1
6
)
>
,
 
 
 
 
p
u
b
 
c
a
n
d
i
d
a
t
e
:
 
S
e
a
r
c
h
E
n
t
r
y
C
a
n
d
i
d
a
t
e
,
 
 
 
 
p
u
b
 
d
i
r
e
c
t
i
o
n
:
 
i
3
2
,
 
 
 
 
p
u
b
 
p
a
t
h
_
h
e
i
g
h
t
:
 
i
3
2
,
}
/
/
/
 
I
n
p
u
t
s
 
o
f
 
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
'
s
 
t
r
a
i
n
 
a
r
m
s
,
 
s
a
m
p
l
e
d
 
f
r
o
m
 
t
h
e
 
s
e
a
r
c
h
i
n
g
 
F
o
o
t
.
#
[
d
e
r
i
v
e
(
C
l
o
n
e
,
 
C
o
p
y
)
]
p
u
b
 
s
t
r
u
c
t
 
T
r
a
i
n
S
e
a
r
c
h
P
o
s
e
 
{
 
 
 
 
p
u
b
 
f
a
c
i
n
g
_
o
c
t
a
n
t
:
 
u
8
,
 
 
 
 
p
u
b
 
l
e
v
e
l
:
 
i
3
2
,
}
p
u
b
 
t
r
a
i
t
 
S
e
a
r
c
h
F
o
o
t
E
n
t
r
y
 
{
 
 
 
 
/
/
/
 
A
 
t
r
a
i
n
'
s
 
b
o
d
y
 
f
a
c
i
n
g
 
a
n
d
 
i
t
s
 
s
i
g
n
e
d
 
L
o
c
a
t
i
o
n
.
Z
 
i
n
 
h
e
i
g
h
t
 
l
e
v
e
l
s
.
 
 
 
 
f
n
 
t
r
a
i
n
_
p
o
s
e
(
&
s
e
l
f
)
 
-
>
 
O
p
t
i
o
n
<
T
r
a
i
n
S
e
a
r
c
h
P
o
s
e
>
 
{
 
 
 
 
 
 
 
 
N
o
n
e
 
 
 
 
}
 
 
 
 
f
n
 
c
l
a
s
s
i
f
y
(
&
s
e
l
f
,
 
q
u
e
r
y
:
 
S
e
a
r
c
h
E
n
t
r
y
Q
u
e
r
y
)
 
-
>
 
R
e
s
u
l
t
<
u
8
,
 
S
t
r
i
n
g
>
;
 
 
 
 
/
/
/
 
S
u
c
c
e
s
s
f
u
l
-
s
e
a
r
c
h
 
f
i
n
i
s
h
i
n
g
 
r
e
a
d
s
 
F
o
o
t
4
D
C
7
6
0
 
a
n
d
 
H
o
u
s
e
 
t
h
r
e
a
t
 
s
t
a
t
e
.
 
 
 
 
/
/
/
 
M
i
s
s
i
n
g
 
p
r
o
v
i
d
e
r
s
 
a
r
e
 
e
x
p
l
i
c
i
t
,
 
n
e
v
e
r
 
a
 
s
i
l
e
n
t
l
y
 
a
s
s
u
m
e
d
 
c
o
e
f
f
i
c
i
e
n
t
.
 
 
 
 
f
n
 
f
i
n
i
s
h
i
n
g
_
t
h
r
e
a
t
_
c
o
e
f
f
i
c
i
e
n
t
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
)
 
-
>
 
R
e
s
u
l
t
<
c
r
a
t
e
:
:
u
t
i
l
:
:
n
a
t
i
v
e
_
x
8
7
:
:
N
a
t
i
v
e
F
6
4
B
i
t
s
,
 
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
E
r
r
(
"
F
o
o
t
 
f
i
n
i
s
h
i
n
g
 
c
o
e
f
f
i
c
i
e
n
t
 
i
s
 
u
n
a
v
a
i
l
a
b
l
e
"
.
i
n
t
o
(
)
)
 
 
 
 
}
 
 
 
 
f
n
 
f
i
n
i
s
h
i
n
g
_
h
o
u
s
e
_
t
h
r
e
a
t
(
&
s
e
l
f
,
 
_
c
o
o
r
d
:
 
(
i
1
6
,
 
i
1
6
)
)
 
-
>
 
R
e
s
u
l
t
<
i
3
2
,
 
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
E
r
r
(
"
F
o
o
t
 
f
i
n
i
s
h
i
n
g
 
H
o
u
s
e
 
t
h
r
e
a
t
 
s
t
a
t
e
 
i
s
 
u
n
a
v
a
i
l
a
b
l
e
"
.
i
n
t
o
(
)
)
 
 
 
 
}
 
 
 
 
/
/
/
5
8
5
F
4
0
 
r
e
a
d
s
 
H
o
u
s
e
+
5
7
E
4
 
d
i
r
e
c
t
l
y
,
 
w
i
t
h
o
u
t
 
a
 
M
a
p
 
l
o
o
k
u
p
.
 
 
 
 
f
n
 
h
i
e
r
a
r
c
h
y
_
h
o
u
s
e
_
t
h
r
e
a
t
(
&
s
e
l
f
,
 
_
p
a
d
d
e
d
_
i
n
d
e
x
:
 
i
3
2
)
 
-
>
 
R
e
s
u
l
t
<
i
3
2
,
 
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
E
r
r
(
"
F
o
o
t
 
h
i
e
r
a
r
c
h
y
 
H
o
u
s
e
 
t
h
r
e
a
t
 
s
t
a
t
e
 
i
s
 
u
n
a
v
a
i
l
a
b
l
e
"
.
i
n
t
o
(
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
u
r
g
e
n
c
y
-
0
 
c
o
d
e
-
2
 
c
h
a
i
n
 
o
f
 
`
A
S
t
a
r
_
c
o
m
p
u
t
e
_
e
d
g
e
_
c
o
s
t
`
 
 
 
 
/
/
/
 
(
`
0
x
0
0
4
2
9
8
8
6
.
.
0
x
0
0
4
2
9
9
8
4
`
)
 
f
r
o
m
 
t
h
e
 
f
i
r
s
t
 
o
b
j
e
c
t
 
o
f
 
`
c
e
l
l
`
'
s
 
`
l
a
y
e
r
`
 
 
 
 
/
/
/
 
l
i
s
t
:
 
w
h
e
t
h
e
r
 
t
h
e
 
t
r
a
f
f
i
c
 
a
h
e
a
d
 
j
a
m
s
.
 
I
t
 
r
e
a
d
s
 
l
i
v
e
 
o
b
j
e
c
t
s
,
 
s
o
 
a
 
 
 
 
/
/
/
 
r
e
c
e
i
v
e
r
 
w
i
t
h
o
u
t
 
t
h
e
m
 
h
a
s
 
n
o
 
a
n
s
w
e
r
.
 
 
 
 
f
n
 
c
o
d
e
2
_
c
h
a
i
n
_
j
a
m
s
(
&
s
e
l
f
,
 
_
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
_
l
a
y
e
r
:
 
M
o
v
e
m
e
n
t
L
a
y
e
r
)
 
-
>
 
R
e
s
u
l
t
<
b
o
o
l
,
 
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
E
r
r
(
"
F
o
o
t
 
c
o
d
e
-
2
 
c
h
a
i
n
 
i
s
 
u
n
a
v
a
i
l
a
b
l
e
"
.
i
n
t
o
(
)
)
 
 
 
 
}
 
 
 
 
/
/
/
4
2
9
C
1
A
 
r
u
n
s
 
a
f
t
e
r
 
w
r
a
p
p
e
r
 
a
d
m
i
s
s
i
o
n
.
 
O
n
e
 
t
r
a
n
s
a
c
t
i
o
n
 
i
s
 
r
e
t
a
i
n
e
d
 
t
h
r
o
u
g
h
 
 
 
 
/
/
/
A
*
 
a
n
d
 
b
o
t
h
 
f
i
n
i
s
h
i
n
g
 
p
a
s
s
e
s
;
 
f
i
x
t
u
r
e
s
 
m
a
y
 
s
u
p
p
l
y
 
t
h
e
i
r
 
s
t
a
t
i
c
 
o
v
e
r
l
a
y
.
 
 
 
 
f
n
 
p
r
e
p
a
r
e
_
s
e
a
r
c
h
_
m
a
r
k
e
r
s
(
&
s
e
l
f
)
 
-
>
 
R
e
s
u
l
t
<
O
p
t
i
o
n
<
(
u
8
,
 
&
S
e
a
r
c
h
M
a
r
k
e
r
O
v
e
r
l
a
y
)
>
,
 
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
O
k
(
N
o
n
e
)
 
 
 
 
}
 
 
 
 
f
n
 
p
r
e
p
a
r
e
d
_
s
e
a
r
c
h
_
m
a
r
k
e
r
s
(
&
s
e
l
f
)
 
-
>
 
O
p
t
i
o
n
<
&
S
e
a
r
c
h
M
a
r
k
e
r
O
v
e
r
l
a
y
>
 
{
 
 
 
 
 
 
 
 
N
o
n
e
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
t
h
e
 
F
o
o
t
 
i
s
 
a
 
U
n
i
t
 
(
`
W
h
a
t
A
m
I
`
 
1
)
 
w
h
o
s
e
 
t
y
p
e
 
i
s
 
`
P
a
s
s
i
v
e
=
`
 
 
 
 
/
/
/
 
(
`
U
n
i
t
T
y
p
e
+
0
x
E
0
C
`
)
,
 
w
h
i
c
h
 
A
S
t
a
r
 
r
e
a
d
s
 
o
n
c
e
 
(
`
0
x
0
0
4
2
9
D
2
F
.
.
0
x
0
0
4
2
9
D
4
C
`
)
:
 
 
 
 
/
/
/
 
s
u
c
h
 
a
 
s
e
a
r
c
h
 
n
e
v
e
r
 
t
a
k
e
s
 
t
h
e
 
b
l
o
c
k
e
d
-
g
o
a
l
 
t
a
i
l
.
 
 
 
 
f
n
 
i
s
_
p
a
s
s
i
v
e
_
u
n
i
t
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
}
 
 
 
 
/
/
/
 
V
E
R
A
-
o
n
l
y
,
 
n
e
v
e
r
 
n
a
t
i
v
e
:
 
a
s
k
e
d
 
a
f
t
e
r
 
e
v
e
r
y
 
[
`
P
R
O
G
R
E
S
S
_
S
T
R
I
D
E
`
]
 
 
 
 
/
/
/
 
e
x
p
a
n
s
i
o
n
s
 
w
i
t
h
 
t
h
e
 
e
x
p
a
n
s
i
o
n
s
 
t
h
i
s
 
c
e
l
l
 
s
e
a
r
c
h
 
h
a
s
 
m
a
d
e
.
 
`
f
a
l
s
e
`
 
 
 
 
/
/
/
 
s
t
o
p
s
 
i
t
 
w
i
t
h
 
[
`
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
S
t
o
p
p
e
d
`
]
,
 
w
h
i
c
h
 
n
o
 
r
e
t
r
y
 
 
 
 
/
/
/
 
f
o
l
l
o
w
s
.
 
G
o
i
n
g
 
o
n
 
c
h
a
n
g
e
s
 
n
o
t
h
i
n
g
.
 
T
h
e
 
p
a
t
h
 
b
a
t
c
h
 
s
t
o
p
s
 
a
 
c
o
d
e
-
2
 
 
 
 
/
/
/
 
r
e
-
p
a
t
h
 
w
h
o
s
e
 
a
n
s
w
e
r
 
i
t
s
 
t
u
r
n
'
s
 
b
u
d
g
e
t
 
c
u
t
s
 
w
h
a
t
e
v
e
r
 
t
h
e
 
s
e
a
r
c
h
 
f
i
n
d
s
.
 
 
 
 
f
n
 
k
e
e
p
s
_
s
e
a
r
c
h
i
n
g
(
&
s
e
l
f
,
 
_
e
x
p
a
n
d
e
d
:
 
u
3
2
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
}
/
/
/
 
T
h
e
 
m
o
v
e
r
 
f
a
c
t
s
 
e
v
e
r
y
 
s
e
a
r
c
h
 
e
n
t
r
y
 
c
a
r
r
i
e
s
:
 
`
u
r
g
e
n
c
y
`
 
d
r
i
v
e
s
 
t
h
e
 
c
o
d
e
-
2
/
/
/
 
e
s
c
a
l
a
t
i
o
n
,
 
a
n
d
 
`
f
o
o
t
_
e
n
t
r
y
`
 
i
s
 
t
h
e
 
F
o
o
t
'
s
 
`
+
0
x
1
A
C
`
 
r
e
c
e
i
v
e
r
.
/
/
/
/
/
/
 
T
h
i
s
 
d
e
l
i
b
e
r
a
t
e
l
y
 
e
x
c
l
u
d
e
s
 
`
a
l
l
o
w
_
z
o
n
e
_
h
i
e
r
a
r
c
h
y
`
 
a
n
d
 
`
p
l
a
y
f
i
e
l
d
_
b
o
u
n
d
s
`
/
/
/
 
(
h
i
e
r
a
r
c
h
y
 
a
d
m
i
s
s
i
o
n
,
 
n
o
t
 
p
e
r
-
n
e
i
g
h
b
o
u
r
 
c
o
s
t
)
 
a
n
d
 
b
o
t
h
 
m
o
v
e
m
e
n
t
-
z
o
n
e
/
/
/
 
p
a
r
a
m
e
t
e
r
s
:
 
`
m
z
`
 
s
e
l
e
c
t
s
 
t
h
e
 
z
o
n
e
 
m
a
p
/
h
i
e
r
a
r
c
h
y
 
t
o
 
c
o
n
s
u
l
t
,
 
w
h
i
l
e
/
/
/
 
`
m
o
v
e
m
e
n
t
_
z
o
n
e
`
 
i
s
 
t
h
e
 
m
o
v
e
r
'
s
 
o
w
n
 
z
o
n
e
,
 
a
n
d
 
`
m
o
v
e
m
e
n
t
_
z
o
n
e
.
u
n
w
r
a
p
_
o
r
(
m
z
)
`
/
/
/
 
i
s
 
t
h
e
 
d
o
c
u
m
e
n
t
e
d
 
f
a
l
l
b
a
c
k
 
b
e
t
w
e
e
n
 
t
h
e
m
.
#
[
d
e
r
i
v
e
(
C
l
o
n
e
,
 
C
o
p
y
)
]
p
u
b
 
s
t
r
u
c
t
 
M
o
v
e
r
S
e
a
r
c
h
F
a
c
t
s
<
'
a
>
 
{
 
 
 
 
p
u
b
 
u
r
g
e
n
c
y
:
 
u
8
,
 
 
 
 
p
u
b
 
f
o
o
t
_
e
n
t
r
y
:
 
&
'
a
 
d
y
n
 
S
e
a
r
c
h
F
o
o
t
E
n
t
r
y
,
    /// The shared goal field of the search's goal cell, when one is given;
    /// see [`AStarOptions::field`].
    pub field: Option<&'a GoalField>,
}
/
/
/
 
R
e
c
o
n
s
t
r
u
c
t
 
a
 
l
a
y
e
r
e
d
 
p
a
t
h
 
f
r
o
m
 
d
u
a
l
 
c
a
m
e
_
f
r
o
m
 
a
r
r
a
y
s
.
/
/
/
 
W
a
l
k
s
 
b
a
c
k
w
a
r
d
 
f
r
o
m
 
g
o
a
l
 
u
s
i
n
g
 
`
d
e
c
o
d
e
_
f
r
o
m
`
 
t
o
 
f
o
l
l
o
w
 
t
h
e
 
p
a
r
e
n
t
 
c
h
a
i
n
/
/
/
 
a
c
r
o
s
s
 
g
r
o
u
n
d
/
b
r
i
d
g
e
 
t
r
a
n
s
i
t
i
o
n
s
.
f
n
 
r
e
c
o
n
s
t
r
u
c
t
_
p
a
t
h
_
d
u
a
l
(
 
 
 
 
g
r
o
u
n
d
:
 
&
C
l
o
s
e
d
L
a
y
e
r
,
 
 
 
 
b
r
i
d
g
e
:
 
&
C
l
o
s
e
d
L
a
y
e
r
,
 
 
 
 
s
t
a
r
t
_
i
d
x
:
 
u
s
i
z
e
,
 
 
 
 
s
t
a
r
t
_
o
n
_
b
r
i
d
g
e
:
 
b
o
o
l
,
 
 
 
 
g
o
a
l
_
i
d
x
:
 
u
s
i
z
e
,
 
 
 
 
g
o
a
l
_
o
n
_
b
r
i
d
g
e
:
 
b
o
o
l
,
 
 
 
 
w
i
d
t
h
:
 
u
s
i
z
e
,
)
 
-
>
 
V
e
c
<
L
a
y
e
r
e
d
P
a
t
h
S
t
e
p
>
 
{
 
 
 
 
l
e
t
 
m
u
t
 
p
a
t
h
 
=
 
V
e
c
:
:
n
e
w
(
)
;
 
 
 
 
l
e
t
 
m
u
t
 
c
u
r
r
e
n
t
_
i
d
x
 
=
 
g
o
a
l
_
i
d
x
;
 
 
 
 
l
e
t
 
m
u
t
 
c
u
r
r
e
n
t
_
b
r
i
d
g
e
 
=
 
g
o
a
l
_
o
n
_
b
r
i
d
g
e
;
 
 
 
 
l
o
o
p
 
{
 
 
 
 
 
 
 
 
l
e
t
 
x
 
=
 
(
c
u
r
r
e
n
t
_
i
d
x
 
%
 
w
i
d
t
h
)
 
a
s
 
u
1
6
;
 
 
 
 
 
 
 
 
l
e
t
 
y
 
=
 
(
c
u
r
r
e
n
t
_
i
d
x
 
/
 
w
i
d
t
h
)
 
a
s
 
u
1
6
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
e
r
 
=
 
i
f
 
c
u
r
r
e
n
t
_
b
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
B
r
i
d
g
e
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
G
r
o
u
n
d
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
d
e
s
c
r
i
p
t
o
r
 
=
 
i
f
 
c
u
r
r
e
n
t
_
b
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
.
g
e
t
(
c
u
r
r
e
n
t
_
i
d
x
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
.
g
e
t
(
c
u
r
r
e
n
t
_
i
d
x
)
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
p
a
t
h
 
r
e
c
o
n
s
t
r
u
c
t
i
o
n
 
r
e
a
c
h
e
d
 
a
 
c
e
l
l
 
t
h
i
s
 
s
e
a
r
c
h
 
n
e
v
e
r
 
c
l
o
s
e
d
"
)
;
 
 
 
 
 
 
 
 
p
a
t
h
.
p
u
s
h
(
L
a
y
e
r
e
d
P
a
t
h
S
t
e
p
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
x
:
 
x
,
 
 
 
 
 
 
 
 
 
 
 
 
r
y
:
 
y
,
 
 
 
 
 
 
 
 
 
 
 
 
l
a
y
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
t
h
_
h
e
i
g
h
t
:
 
d
e
s
c
r
i
p
t
o
r
.
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
i
f
 
c
u
r
r
e
n
t
_
i
d
x
 
=
=
 
s
t
a
r
t
_
i
d
x
 
&
&
 
c
u
r
r
e
n
t
_
b
r
i
d
g
e
 
=
=
 
s
t
a
r
t
_
o
n
_
b
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
r
e
a
k
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
e
n
c
o
d
e
d
 
=
 
d
e
s
c
r
i
p
t
o
r
.
p
a
r
e
n
t
;
 
 
 
 
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
_
n
e
!
(
 
 
 
 
 
 
 
 
 
 
 
 
e
n
c
o
d
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
u
3
2
:
:
M
A
X
,
 
 
 
 
 
 
 
 
 
 
 
 
"
r
e
c
o
n
s
t
r
u
c
t
_
p
a
t
h
_
d
u
a
l
:
 
h
i
t
 
u
n
v
i
s
i
t
e
d
 
c
e
l
l
 
a
t
 
i
d
x
=
{
}
 
b
r
i
d
g
e
=
{
}
"
,
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
_
i
d
x
,
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
_
b
r
i
d
g
e
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
p
a
r
e
n
t
_
i
d
x
,
 
p
a
r
e
n
t
_
b
r
i
d
g
e
)
 
=
 
d
e
c
o
d
e
_
f
r
o
m
(
e
n
c
o
d
e
d
)
;
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
_
i
d
x
 
=
 
p
a
r
e
n
t
_
i
d
x
;
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
_
b
r
i
d
g
e
 
=
 
p
a
r
e
n
t
_
b
r
i
d
g
e
;
 
 
 
 
}
 
 
 
 
p
a
t
h
.
r
e
v
e
r
s
e
(
)
;
 
 
 
 
p
a
t
h
}

/// The route the shared goal field's gradient gives from `start` to `goal`,
/// as the path's cells, when the mover may take every cell of the walk.
///
/// The field's plane is the path grid's ground walkability, so the walk is
/// on the ground layer; the mover's own admission (`Foot+1AC`,
/// `0x00429F54`) decides every cell of it, as it decides every cell of the
/// search. A cell the mover refuses sends the search back to the stock one
/// (`None`), so the field is a guide and never a route of its own.
///
/// The goal's own refusal is the native's blocked-goal tail
/// (`0x0042A3F8`): the route then ends at the cell before it, so the mover
/// walks as close to the refused target as it can. A passive Unit and a
/// start adjacent to the goal take no such tail (`0x0042A183`), and the
/// walk gives none either: the stock search decides those.
///
/// The hierarchy's corridor does not bound the walk. The corridor is the
/// native search's own filter over the cells it expands (`0x00429E7F..`),
/// and the native abandons it when its precheck fails: it clears the flag
/// and runs the plain search over the whole map (`0x0042CB8B..0x0042CBA1`
/// and the fallback at `0x0042CB22..0x0042CB3F`). The corridor is one
/// search's own route from its own start, so a field shared by the movers
/// of a mass order cannot hold to all of them. The walk's route is therefore
/// the plain search's kind of route, not the corridor search's, and the
/// mode says so.
fn gradient_route(
    grid: &PathGrid,
    field: &GoalField,
    start: (u16, u16),
    goal: (u16, u16),
    start_height: i16,
    goal_height: i16,
    resolved_terrain: Option<&ResolvedTerrainGrid>,
    entry: &dyn SearchFootEntry,
    passive_unit: bool,
) -> Option<Vec<LayeredPathStep>> {
    let route = field.route_cells_from(start)?;
    let mut steps: Vec<LayeredPathStep> = Vec::with_capacity(route.len());
    let mut height = start_height;
    // The corrected high bridge deck of a cell, the one the stock search
    // gives its own neighbours (`compute_node_height`'s corrected decks).
    let corrected_deck = |coord: (u16, u16), cell: &PathCell| -> Option<i16> {
        if !cell.has_structural_bridge() {
            return None;
        }
        resolved_terrain?.corrected_high_bridge_deck_level(coord)
    };
    for pair in route.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        if !search_cell_allocated(resolved_terrain, to) {
            return None;
        }
        let parent_cell = grid.cell(from.0, from.1)?;
        let child_cell = grid.cell(to.0, to.1)?;
        let child_height = compute_node_height(
            height,
            Some(parent_cell),
            child_cell,
            [corrected_deck(from, parent_cell), corrected_deck(to, child_cell)],
        );
        if is_at_bridge_level(child_height, child_cell) {
            // The field's plane is the ground one, so a deck cell is not on
            // the walk: the stock search routes over it.
            return None;
        }
        let direction =
            crate::sim::components::direction_from_step((from.0 as i16, from.1 as i16), to);
        let class = entry
            .classify(SearchEntryQuery {
                from: Some(from),
                candidate: SearchEntryCandidate::CopiedCoord(to),
                direction: i32::from(direction),
                path_height: i32::from(height),
            })
            .ok()?;
        if class >= 7 {
            // The goal refuses the mover (`0x0042A17D`): the tail ends the
            // route at the cell before it.
            if to == goal
                && !passive_unit
                && !steps.is_empty()
                && blocked_goal_height_matches(height, goal_height)
            {
                break;
            }
            return None;
        }
        steps.push(LayeredPathStep {
            rx: to.0,
            ry: to.1,
            layer: MovementLayer::Ground,
            path_height: child_height,
        });
        height = child_height;
    }
    if let Some(last) = steps.last()
        // The walk has to reach the goal's own height, as the search's goal
        // test (`0x00429D7F`) requires.
        && (last.rx, last.ry) == goal
        && last.path_height != goal_height
    {
        return None;
    }
    let mut path = Vec::with_capacity(steps.len() + 1);
    path.push(LayeredPathStep {
        rx: start.0,
        ry: start.1,
        layer: MovementLayer::Ground,
        path_height: start_height,
    });
    path.extend(steps);
    Some(path)
}
/
/
/
 
U
n
i
f
i
e
d
 
A
*
 
s
e
a
r
c
h
 
w
i
t
h
 
h
e
i
g
h
t
-
b
a
s
e
d
 
b
r
i
d
g
e
 
r
o
u
t
i
n
g
.
/
/
/
/
/
/
 
M
a
t
c
h
e
s
 
g
a
m
e
m
d
.
e
x
e
'
s
 
s
i
n
g
l
e
 
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
 
(
0
x
0
0
4
2
9
a
9
0
)
.
 
U
s
e
s
 
d
u
a
l
 
c
l
o
s
e
d
/
/
/
 
l
i
s
t
s
 
(
g
r
o
u
n
d
/
b
r
i
d
g
e
)
 
p
e
r
 
c
e
l
l
,
 
w
i
t
h
 
c
l
o
s
e
d
-
l
i
s
t
 
s
e
l
e
c
t
i
o
n
 
b
a
s
e
d
 
o
n
 
t
h
e
/
/
/
 
C
U
R
R
E
N
T
 
n
o
d
e
'
s
 
h
e
i
g
h
t
 
v
s
 
n
e
i
g
h
b
o
r
'
s
 
g
r
o
u
n
d
_
l
e
v
e
l
 
(
n
o
t
 
c
o
m
p
u
t
e
d
 
n
e
i
g
h
b
o
r
 
h
e
i
g
h
t
)
.
/
/
/
/
/
/
 
A
l
w
a
y
s
 
r
e
t
u
r
n
s
 
`
V
e
c
<
L
a
y
e
r
e
d
P
a
t
h
S
t
e
p
>
`
 
w
i
t
h
 
p
e
r
-
c
e
l
l
 
l
a
y
e
r
 
i
n
f
o
 
d
e
r
i
v
e
d
 
f
r
o
m
/
/
/
 
h
e
i
g
h
t
 
c
o
m
p
a
r
i
s
o
n
.
 
T
h
i
n
 
p
u
b
l
i
c
 
w
r
a
p
p
e
r
s
 
e
x
t
r
a
c
t
 
`
(
u
1
6
,
 
u
1
6
)
`
 
f
o
r
 
c
a
l
l
e
r
s
 
t
h
a
t
/
/
/
 
d
o
n
'
t
 
n
e
e
d
 
l
a
y
e
r
 
i
n
f
o
.
/
/
/
/
/
/
 
A
c
c
e
p
t
s
 
b
l
o
c
k
e
d
 
s
t
a
r
t
 
c
e
l
l
s
:
 
a
 
u
n
i
t
 
s
t
a
n
d
i
n
g
 
i
n
 
a
n
 
i
m
p
a
s
s
a
b
l
e
 
c
e
l
l
 
(
e
.
g
.
/
/
/
 
i
n
s
i
d
e
 
a
 
b
u
i
l
d
i
n
g
 
f
o
o
t
p
r
i
n
t
)
 
c
a
n
 
s
t
i
l
l
 
p
a
t
h
f
i
n
d
 
o
u
t
 
v
i
a
 
a
n
y
 
w
a
l
k
a
b
l
e
/
/
/
 
n
e
i
g
h
b
o
r
.
 
R
e
f
u
s
a
l
 
a
n
d
 
u
n
a
v
a
i
l
a
b
l
e
 
l
i
v
e
 
i
n
p
u
t
s
 
r
e
m
a
i
n
 
d
i
s
t
i
n
c
t
 
e
r
r
o
r
s
.
p
u
b
 
f
n
 
a
s
t
a
r
_
s
e
a
r
c
h
(
 
 
 
 
g
r
i
d
:
 
&
P
a
t
h
G
r
i
d
,
 
 
 
 
r
e
q
u
e
s
t
e
d
_
s
t
a
r
t
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
s
t
a
r
t
_
l
a
y
e
r
:
 
M
o
v
e
m
e
n
t
L
a
y
e
r
,
 
 
 
 
r
e
q
u
e
s
t
e
d
_
g
o
a
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
o
p
t
i
o
n
s
:
 
&
A
S
t
a
r
O
p
t
i
o
n
s
<
'
_
>
,
)
 
-
>
 
R
e
s
u
l
t
<
V
e
c
<
L
a
y
e
r
e
d
P
a
t
h
S
t
e
p
>
,
 
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
>
 
{
 
 
 
 
a
s
t
a
r
_
s
e
a
r
c
h
_
a
l
o
n
g
_
r
o
u
t
e
(
 
 
 
 
 
 
 
 
g
r
i
d
,
 
 
 
 
 
 
 
 
r
e
q
u
e
s
t
e
d
_
s
t
a
r
t
,
 
 
 
 
 
 
 
 
s
t
a
r
t
_
l
a
y
e
r
,
 
 
 
 
 
 
 
 
r
e
q
u
e
s
t
e
d
_
g
o
a
l
,
 
 
 
 
 
 
 
 
o
p
t
i
o
n
s
,
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
)
}
/
/
/
 
[
`
a
s
t
a
r
_
s
e
a
r
c
h
`
]
,
 
a
l
s
o
 
w
r
i
t
i
n
g
 
t
o
 
`
p
r
o
g
r
e
s
s
`
 
h
o
w
 
f
a
r
 
t
h
e
 
s
e
a
r
c
h
 
g
o
t
 
a
l
o
n
g
/
/
/
 
t
h
e
 
h
i
e
r
a
r
c
h
y
 
g
a
t
e
'
s
 
l
e
v
e
l
-
0
 
r
o
u
t
e
,
 
w
h
i
c
h
 
t
h
e
 
r
e
t
r
y
 
a
f
t
e
r
 
a
 
f
a
i
l
e
d
/
/
/
 
s
e
a
r
c
h
 
r
e
a
d
s
.
f
n
 
a
s
t
a
r
_
s
e
a
r
c
h
_
a
l
o
n
g
_
r
o
u
t
e
(
 
 
 
 
g
r
i
d
:
 
&
P
a
t
h
G
r
i
d
,
 
 
 
 
r
e
q
u
e
s
t
e
d
_
s
t
a
r
t
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
s
t
a
r
t
_
l
a
y
e
r
:
 
M
o
v
e
m
e
n
t
L
a
y
e
r
,
 
 
 
 
r
e
q
u
e
s
t
e
d
_
g
o
a
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
o
p
t
i
o
n
s
:
 
&
A
S
t
a
r
O
p
t
i
o
n
s
<
'
_
>
,
 
 
 
 
m
u
t
 
p
r
o
g
r
e
s
s
:
 
O
p
t
i
o
n
<
&
m
u
t
 
R
o
u
t
e
P
r
o
g
r
e
s
s
>
,
)
 
-
>
 
R
e
s
u
l
t
<
V
e
c
<
L
a
y
e
r
e
d
P
a
t
h
S
t
e
p
>
,
 
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
>
 
{
 
 
 
 
/
/
 
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
 
(
0
x
0
0
4
2
9
A
A
1
.
.
0
x
0
0
4
2
9
A
E
B
)
 
r
e
f
u
s
e
s
 
a
 
n
u
l
l
 
e
n
d
p
o
i
n
t
 
 
 
 
/
/
 
b
e
f
o
r
e
 
a
s
k
i
n
g
 
t
h
e
 
F
o
o
t
 
a
b
o
u
t
 
a
 
n
e
i
g
h
b
o
u
r
.
 
A
 
p
a
c
k
e
d
 
c
o
o
r
d
i
n
a
t
e
 
c
a
n
 
 
 
 
/
/
 
a
l
i
a
s
 
a
 
r
e
a
l
 
c
e
l
l
;
 
t
h
e
 
c
l
o
s
e
d
 
l
i
s
t
 
u
s
e
s
 
t
h
a
t
 
c
e
l
l
'
s
 
+
0
x
2
4
 
c
o
o
r
d
i
n
a
t
e
s
 
 
 
 
/
/
 
(
0
x
0
0
4
2
9
C
1
F
)
,
 
w
h
i
l
e
 
A
S
t
a
r
_
c
r
e
a
t
e
_
n
o
d
e
 
(
0
x
0
0
4
2
A
5
4
A
)
 
u
s
e
s
 
t
h
e
 
r
a
w
 
g
o
a
l
 
 
 
 
/
/
 
f
o
r
 
i
t
s
 
d
i
s
t
a
n
c
e
 
e
s
t
i
m
a
t
e
.
 
 
 
 
l
e
t
 
r
e
s
o
l
v
e
_
e
n
d
p
o
i
n
t
 
=
 
|
c
o
o
r
d
:
 
(
u
1
6
,
 
u
1
6
)
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
m
a
t
c
h
 
o
p
t
i
o
n
s
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
t
e
r
r
a
i
n
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
n
d
e
x
 
=
 
t
e
r
r
a
i
n
.
n
a
t
i
v
e
_
f
i
x
e
d
_
c
e
l
l
_
i
n
d
e
x
(
c
o
o
r
d
.
0
 
a
s
 
i
1
6
,
 
c
o
o
r
d
.
1
 
a
s
 
i
1
6
)
?
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
t
e
r
r
a
i
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
t
i
v
e
_
c
e
l
l
_
c
o
o
r
d
(
c
r
a
t
e
:
:
m
a
p
:
:
c
e
l
l
_
i
n
d
e
x
:
:
N
a
t
i
v
e
C
e
l
l
I
d
e
n
t
i
t
y
:
:
R
e
a
l
(
i
n
d
e
x
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
x
 
a
s
 
u
1
6
,
 
y
 
a
s
 
u
1
6
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
c
o
o
r
d
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
g
r
i
d
.
c
e
l
l
(
x
,
 
y
)
.
m
a
p
(
|
c
e
l
l
|
 
(
(
x
,
 
y
)
,
 
c
e
l
l
)
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
(
s
t
a
r
t
,
 
s
t
a
r
t
_
c
e
l
l
)
 
=
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
_
e
n
d
p
o
i
n
t
(
r
e
q
u
e
s
t
e
d
_
s
t
a
r
t
)
.
o
k
_
o
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
S
e
a
r
c
h
E
x
h
a
u
s
t
e
d
)
?
;
 
 
 
 
l
e
t
 
(
g
o
a
l
,
 
g
o
a
l
_
c
e
l
l
)
 
=
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
_
e
n
d
p
o
i
n
t
(
r
e
q
u
e
s
t
e
d
_
g
o
a
l
)
.
o
k
_
o
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
S
e
a
r
c
h
E
x
h
a
u
s
t
e
d
)
?
;
 
 
 
 
/
/
 
O
r
i
g
i
n
a
l
4
2
9
A
9
0
.
.
4
2
9
B
5
A
 
w
i
d
e
n
s
 
s
i
g
n
e
d
 
l
e
v
e
l
s
 
b
e
f
o
r
e
 
a
d
d
i
n
g
 
t
h
e
 
b
r
i
d
g
e
 
 
 
 
/
/
 
o
f
f
s
e
t
.
 
T
h
e
 
g
o
a
l
'
s
 
r
a
w
 
s
t
r
u
c
t
u
r
a
l
 
f
l
a
g
 
s
e
l
e
c
t
s
 
i
t
s
 
h
e
i
g
h
t
 
e
v
e
n
 
w
h
e
n
 
 
 
 
/
/
 
i
t
s
 
e
v
e
n
t
u
a
l
 
F
o
o
t
 
a
d
m
i
s
s
i
o
n
 
r
e
f
u
s
e
s
 
i
t
 
(
t
h
e
 
b
l
o
c
k
e
d
-
g
o
a
l
 
t
a
i
l
 
s
t
i
l
l
 
r
u
n
s
)
.
 
 
 
 
/
/
 
R
e
s
i
d
u
a
l
:
 
t
h
e
 
A
i
r
c
r
a
f
t
 
(
W
h
a
t
A
m
I
 
2
)
 
a
r
m
s
 
a
t
 
0
x
0
0
4
2
9
A
F
9
/
0
x
0
0
4
2
9
B
2
A
,
 
w
h
i
c
h
 
 
 
 
/
/
 
k
e
e
p
 
t
h
e
 
p
l
a
i
n
 
l
e
v
e
l
 
a
t
 
b
o
t
h
 
e
n
d
s
,
 
a
r
e
 
n
o
t
 
p
o
r
t
e
d
;
 
n
o
 
A
i
r
c
r
a
f
t
 
r
e
a
c
h
e
s
 
 
 
 
/
/
 
F
o
o
t
C
l
a
s
s
:
:
F
i
n
d
_
P
a
t
h
,
 
t
h
i
s
 
s
e
a
r
c
h
'
s
 
o
n
e
 
p
r
o
d
u
c
t
i
o
n
 
c
a
l
l
e
r
.
 
 
 
 
l
e
t
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
 
=
 
|
c
o
o
r
d
,
 
c
e
l
l
:
 
&
P
a
t
h
C
e
l
l
|
 
{
 
 
 
 
 
 
 
 
i
f
 
!
c
e
l
l
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
o
p
t
i
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
?
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
r
r
e
c
t
e
d
_
h
i
g
h
_
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
(
c
o
o
r
d
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
s
t
a
r
t
_
d
e
c
k
 
=
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
(
s
t
a
r
t
,
 
s
t
a
r
t
_
c
e
l
l
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
t
a
r
t
_
h
e
i
g
h
t
,
 
g
o
a
l
_
h
e
i
g
h
t
)
 
=
 
i
n
i
t
i
a
l
_
s
e
a
r
c
h
_
h
e
i
g
h
t
s
(
 
 
 
 
 
 
 
 
s
t
a
r
t
_
c
e
l
l
,
 
 
 
 
 
 
 
 
s
t
a
r
t
_
l
a
y
e
r
,
 
 
 
 
 
 
 
 
g
o
a
l
_
c
e
l
l
,
 
 
 
 
 
 
 
 
[
s
t
a
r
t
_
d
e
c
k
,
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
(
g
o
a
l
,
 
g
o
a
l
_
c
e
l
l
)
]
,
 
 
 
 
)
;
 
 
 
 
/
/
 
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
 
0
x
0
0
4
2
9
B
6
4
.
.
0
x
0
0
4
2
9
B
B
0
:
 
L
o
c
a
t
i
o
n
.
Z
 
/
 
L
e
v
e
l
H
e
i
g
h
t
 
i
s
 
 
 
 
/
/
 
c
o
m
p
a
r
e
d
 
w
i
t
h
 
t
h
e
 
O
n
B
r
i
d
g
e
-
a
d
j
u
s
t
e
d
 
s
t
a
r
t
;
 
a
 
s
t
r
u
c
t
u
r
a
l
 
r
a
i
l
 
m
a
y
 
a
d
d
 
 
 
 
/
/
 
f
o
u
r
 
m
o
r
e
 
l
e
v
e
l
s
 
e
v
e
n
 
w
h
e
n
 
t
h
e
 
F
o
o
t
'
s
 
O
n
B
r
i
d
g
e
 
b
y
t
e
 
w
a
s
 
c
l
e
a
r
.
 
A
 
f
i
x
e
d
 
 
 
 
/
/
 
d
e
c
k
 
i
s
 
t
h
e
 
l
e
v
e
l
 
t
h
a
t
 
r
a
i
l
 
s
t
a
n
d
s
 
a
t
.
 
 
 
 
l
e
t
 
t
r
a
i
n
 
=
 
o
p
t
i
o
n
s
.
f
o
o
t
_
e
n
t
r
y
.
t
r
a
i
n
_
p
o
s
e
(
)
;
 
 
 
 
l
e
t
 
t
r
a
i
n
_
o
n
_
r
a
i
l
 
=
 
s
t
a
r
t
_
c
e
l
l
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
 
 
 
 
 
 
 
 
&
&
 
t
r
a
i
n
.
i
s
_
s
o
m
e
_
a
n
d
(
|
p
o
s
e
|
 
p
o
s
e
.
l
e
v
e
l
.
a
b
s
_
d
i
f
f
(
i
3
2
:
:
f
r
o
m
(
s
t
a
r
t
_
h
e
i
g
h
t
)
)
 
>
 
2
)
;
 
 
 
 
i
f
 
t
r
a
i
n
_
o
n
_
r
a
i
l
 
{
 
 
 
 
 
 
 
 
s
t
a
r
t
_
h
e
i
g
h
t
 
=
 
s
t
a
r
t
_
d
e
c
k
.
u
n
w
r
a
p
_
o
r
(
s
t
a
r
t
_
h
e
i
g
h
t
 
+
 
4
)
;
 
 
 
 
}
    // The shared goal field's gradient: a walk down the field's steps
    // instead of a search, when the mover may take every cell of the walk.
    // The field's plane is the ground one, so a mover on a deck, or one
    // heading for a deck, keeps the stock search.
    if let Some(field) = options.field
        && !is_at_bridge_level(start_height, start_cell)
        && !is_at_bridge_level(goal_height, goal_cell)
        && let Some(route) = gradient_route(
            grid,
            field,
            start,
            goal,
            start_height,
            goal_height,
            options.resolved_terrain,
            options.foot_entry,
            options.foot_entry.is_passive_unit(),
        )
    {
        return Ok(route);
    }
 
 
 
 
i
f
 
o
p
t
i
o
n
s
.
h
i
e
r
a
r
c
h
y
_
g
a
t
e
.
i
s
_
s
o
m
e
(
)
 
 
 
 
 
 
 
 
&
&
 
l
e
t
 
S
o
m
e
(
p
r
o
g
r
e
s
s
)
 
=
 
p
r
o
g
r
e
s
s
.
a
s
_
d
e
r
e
f
_
m
u
t
(
)
 
 
 
 
{
 
 
 
 
 
 
 
 
*
p
r
o
g
r
e
s
s
 
=
 
R
o
u
t
e
P
r
o
g
r
e
s
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
n
d
e
x
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
:
 
r
e
q
u
e
s
t
e
d
_
s
t
a
r
t
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
}
 
 
 
 
/
/
 
0
x
0
0
4
2
9
B
F
3
.
.
0
x
0
0
4
2
9
C
0
A
:
 
a
 
s
t
a
r
t
 
c
e
l
l
 
a
n
d
 
h
e
i
g
h
t
 
t
h
a
t
 
a
r
e
 
t
h
e
 
g
o
a
l
'
s
 
 
 
 
/
/
 
s
k
i
p
 
t
h
e
 
s
e
a
r
c
h
,
 
a
n
d
 
A
S
t
a
r
 
r
e
t
u
r
n
s
 
n
o
 
r
o
u
t
e
 
(
0
x
0
0
4
2
A
4
5
1
)
.
 
 
 
 
i
f
 
r
e
q
u
e
s
t
e
d
_
s
t
a
r
t
 
=
=
 
r
e
q
u
e
s
t
e
d
_
g
o
a
l
 
&
&
 
s
t
a
r
t
_
h
e
i
g
h
t
 
=
=
 
g
o
a
l
_
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
S
e
a
r
c
h
E
x
h
a
u
s
t
e
d
)
;
 
 
 
 
}
 
 
 
 
/
/
 
0
x
0
0
4
2
9
C
1
A
 
p
r
e
p
a
r
e
s
 
t
h
e
 
m
a
r
k
e
r
s
 
a
f
t
e
r
 
e
n
d
p
o
i
n
t
 
a
d
m
i
s
s
i
o
n
.
 
T
h
e
 
F
o
o
t
    // retains the transaction for path finishing.
 
 
 
 
l
e
t
 
p
r
e
p
a
r
e
d
 
=
 
o
p
t
i
o
n
s
 
 
 
 
 
 
 
 
.
f
o
o
t
_
e
n
t
r
y
 
 
 
 
 
 
 
 
.
p
r
e
p
a
r
e
_
s
e
a
r
c
h
_
m
a
r
k
e
r
s
(
)
 
 
 
 
 
 
 
 
.
m
a
p
_
e
r
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
E
n
t
r
y
U
n
a
v
a
i
l
a
b
l
e
)
?
;
 
 
 
 
l
e
t
 
(
u
r
g
e
n
c
y
,
 
m
a
r
k
e
r
_
o
v
e
r
l
a
y
)
 
=
 
m
a
t
c
h
 
p
r
e
p
a
r
e
d
 
{
 
 
 
 
 
 
 
 
S
o
m
e
(
(
u
r
g
e
n
c
y
,
 
o
v
e
r
l
a
y
)
)
 
=
>
 
(
u
r
g
e
n
c
y
,
 
S
o
m
e
(
o
v
e
r
l
a
y
)
)
,
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
(
o
p
t
i
o
n
s
.
u
r
g
e
n
c
y
,
 
o
p
t
i
o
n
s
.
m
a
r
k
e
r
_
o
v
e
r
l
a
y
)
,
 
 
 
 
}
;
 
 
 
 
/
/
 
-
-
-
 
A
r
r
a
y
s
 
-
-
-
 
 
 
 
l
e
t
 
w
 
=
 
g
r
i
d
.
w
i
d
t
h
(
)
 
a
s
 
u
s
i
z
e
;
 
 
 
 
l
e
t
 
h
 
=
 
g
r
i
d
.
h
e
i
g
h
t
(
)
 
a
s
 
u
s
i
z
e
;
 
 
 
 
l
e
t
 
t
o
t
a
l
_
c
e
l
l
s
 
=
 
w
 
*
 
h
;
 
 
 
 
/
/
 
T
h
e
 
e
x
p
a
n
s
i
o
n
s
 
m
a
d
e
 
s
o
 
f
a
r
,
 
`
[
E
S
P
+
0
x
2
8
]
`
.
 
 
 
 
l
e
t
 
m
u
t
 
e
x
p
a
n
d
e
d
:
 
u
3
2
 
=
 
0
;
 
 
 
 
/
/
 
P
e
r
s
i
s
t
e
n
t
 
A
*
 
s
c
r
a
t
c
h
 
r
e
u
s
e
d
 
a
c
r
o
s
s
 
c
a
l
l
s
;
 
s
e
e
 
`
P
a
t
h
f
i
n
d
W
o
r
k
s
p
a
c
e
`
.
 
 
 
 
l
e
t
 
f
o
u
n
d
 
=
 
w
i
t
h
_
p
a
t
h
f
i
n
d
_
w
o
r
k
s
p
a
c
e
(
t
o
t
a
l
_
c
e
l
l
s
,
 
|
w
s
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
P
a
t
h
f
i
n
d
W
o
r
k
s
p
a
c
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
f
 
m
u
t
 
g
r
o
u
n
d
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
f
 
m
u
t
 
b
r
i
d
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
f
 
m
u
t
 
o
p
e
n
,
 
 
 
 
 
 
 
 
}
 
=
 
*
w
s
;
 
 
 
 
 
 
 
 
l
e
t
 
s
t
a
r
t
_
i
d
x
 
=
 
s
t
a
r
t
.
1
 
a
s
 
u
s
i
z
e
 
*
 
w
 
+
 
s
t
a
r
t
.
0
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
s
t
a
r
t
 
s
t
a
m
p
 
c
o
m
p
a
r
e
s
 
j
u
s
t
 
t
h
e
 
t
w
o
 
l
e
v
e
l
s
 
(
0
x
0
0
4
2
9
C
3
B
)
.
 
A
 
f
i
x
e
d
 
 
 
 
 
 
 
 
/
/
 
d
e
c
k
 
c
a
n
 
s
i
t
 
a
t
 
t
h
e
 
g
r
o
u
n
d
'
s
 
l
e
v
e
l
,
 
s
o
 
t
h
e
r
e
 
t
h
e
 
l
a
y
e
r
 
d
e
c
i
d
e
s
.
 
 
 
 
 
 
 
 
l
e
t
 
s
t
a
r
t
_
o
n
_
b
r
i
d
g
e
 
=
 
i
f
 
s
t
a
r
t
_
d
e
c
k
.
i
s
_
s
o
m
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
_
l
a
y
e
r
 
=
=
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
B
r
i
d
g
e
 
|
|
 
t
r
a
i
n
_
o
n
_
r
a
i
l
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
_
h
e
i
g
h
t
 
>
 
s
t
a
r
t
_
c
e
l
l
.
s
i
g
n
e
d
_
l
e
v
e
l
(
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
C
l
o
s
e
-
o
n
-
g
e
n
e
r
a
t
i
o
n
:
 
g
a
m
e
m
d
 
s
t
a
m
p
s
 
a
 
(
c
e
l
l
,
 
l
a
y
e
r
)
 
c
l
o
s
e
d
 
a
t
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
m
o
m
e
n
t
 
a
 
n
o
d
e
 
i
s
 
c
r
e
a
t
e
d
 
f
o
r
 
i
t
 
a
n
d
 
f
r
e
e
z
e
s
 
i
t
s
 
g
 
t
h
e
r
e
.
 
T
h
e
 
s
t
a
r
t
 
 
 
 
 
 
 
 
/
/
 
n
o
d
e
 
i
s
 
c
r
e
a
t
e
d
 
b
e
f
o
r
e
 
t
h
e
 
l
o
o
p
,
 
s
o
 
i
t
 
i
s
 
s
t
a
m
p
e
d
 
h
e
r
e
,
 
w
i
t
h
 
g
 
0
.
 
 
 
 
 
 
 
 
l
e
t
 
s
t
a
r
t
_
d
e
s
c
r
i
p
t
o
r
 
=
 
P
a
t
h
D
e
s
c
r
i
p
t
o
r
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
e
n
t
:
 
u
3
2
:
:
M
A
X
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
:
 
c
o
m
p
u
t
e
_
n
o
d
e
_
h
e
i
g
h
t
(
s
t
a
r
t
_
h
e
i
g
h
t
,
 
N
o
n
e
,
 
s
t
a
r
t
_
c
e
l
l
,
 
[
N
o
n
e
;
 
2
]
)
,
 
 
 
 
 
 
 
 
 
 
 
 
g
:
 
0
.
0
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
i
f
 
s
t
a
r
t
_
o
n
_
b
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
.
s
e
t
(
s
t
a
r
t
_
i
d
x
,
 
s
t
a
r
t
_
d
e
s
c
r
i
p
t
o
r
)
;
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
.
s
e
t
(
s
t
a
r
t
_
i
d
x
,
 
s
t
a
r
t
_
d
e
s
c
r
i
p
t
o
r
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
 
0
x
0
0
4
2
9
C
8
7
.
.
0
x
0
0
4
2
9
D
2
5
 
s
t
a
m
p
s
 
t
h
e
 
r
e
a
r
 
t
h
r
e
e
 
 
 
 
 
 
 
 
/
/
 
n
e
i
g
h
b
o
u
r
s
 
c
l
o
s
e
d
 
a
t
 
g
=
0
 
f
o
r
 
t
h
e
 
w
h
o
l
e
 
s
e
a
r
c
h
,
 
e
v
e
n
 
i
f
 
a
 
l
a
t
e
r
 
 
 
 
 
 
 
 
/
/
 
a
p
p
r
o
a
c
h
 
w
o
u
l
d
 
r
e
a
c
h
 
o
n
e
 
f
r
o
m
 
a
 
d
i
f
f
e
r
e
n
t
 
d
i
r
e
c
t
i
o
n
.
 
H
e
r
e
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
s
e
l
e
c
t
e
d
 
l
i
s
t
 
d
e
p
e
n
d
s
 
o
n
 
h
e
i
g
h
t
 
a
l
o
n
e
,
 
i
n
c
l
u
d
i
n
g
 
o
n
 
a
n
 
u
n
f
l
a
g
g
e
d
 
c
e
l
l
.
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
t
r
a
i
n
)
 
=
 
t
r
a
i
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
d
i
r
e
c
t
i
o
n
,
 
(
d
x
,
 
d
y
)
)
 
i
n
 
D
I
R
E
C
T
I
O
N
_
D
E
L
T
A
S
.
i
t
e
r
(
)
.
e
n
u
m
e
r
a
t
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
!
(
3
.
.
=
5
)
.
c
o
n
t
a
i
n
s
(
&
t
r
a
i
n
.
f
a
c
i
n
g
_
o
c
t
a
n
t
.
a
b
s
_
d
i
f
f
(
d
i
r
e
c
t
i
o
n
 
a
s
 
u
8
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
i
n
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
e
i
g
h
b
o
u
r
 
=
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
.
0
.
w
r
a
p
p
i
n
g
_
a
d
d
_
s
i
g
n
e
d
(
*
d
x
 
a
s
 
i
1
6
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
.
1
.
w
r
a
p
p
i
n
g
_
a
d
d
_
s
i
g
n
e
d
(
*
d
y
 
a
s
 
i
1
6
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
(
(
x
,
 
y
)
,
 
c
e
l
l
)
)
 
=
 
r
e
s
o
l
v
e
_
e
n
d
p
o
i
n
t
(
n
e
i
g
h
b
o
u
r
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
e
r
 
=
 
i
f
 
s
t
a
r
t
_
h
e
i
g
h
t
 
>
 
c
e
l
l
.
s
i
g
n
e
d
_
l
e
v
e
l
(
)
 
+
 
1
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
*
b
r
i
d
g
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
*
g
r
o
u
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
a
y
e
r
.
s
e
t
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
u
s
i
z
e
:
:
f
r
o
m
(
y
)
 
*
 
w
 
+
 
u
s
i
z
e
:
:
f
r
o
m
(
x
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
P
a
t
h
D
e
s
c
r
i
p
t
o
r
:
:
U
N
V
I
S
I
T
E
D
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
s
t
a
r
t
 
n
o
d
e
 
i
s
 
e
x
p
a
n
d
e
d
 
f
i
r
s
t
 
a
n
d
 
n
e
v
e
r
 
e
n
t
e
r
s
 
t
h
e
 
o
p
e
n
 
l
i
s
t
 
 
 
 
 
 
 
 
/
/
 
(
c
r
e
a
t
e
d
 
a
t
 
`
0
x
0
0
4
2
9
B
E
6
`
)
.
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
u
r
r
e
n
t
 
=
 
A
S
t
a
r
N
o
d
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
_
c
o
s
t
:
 
h
e
u
r
i
s
t
i
c
(
s
t
a
r
t
,
 
r
e
q
u
e
s
t
e
d
_
g
o
a
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
g
_
c
o
s
t
:
 
0
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
x
:
 
s
t
a
r
t
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
y
:
 
s
t
a
r
t
.
1
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
:
 
s
t
a
r
t
_
d
e
s
c
r
i
p
t
o
r
.
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
o
n
_
b
r
i
d
g
e
:
 
s
t
a
r
t
_
o
n
_
b
r
i
d
g
e
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
`
[
E
S
P
+
0
x
1
3
]
`
 
(
`
0
x
0
0
4
2
9
D
2
F
.
.
0
x
0
0
4
2
9
D
4
C
`
)
:
 
t
h
e
 
F
o
o
t
 
i
s
 
a
 
U
n
i
t
 
w
h
o
s
e
 
 
 
 
 
 
 
 
/
/
 
t
y
p
e
 
i
s
 
`
P
a
s
s
i
v
e
=
`
.
 
 
 
 
 
 
 
 
l
e
t
 
p
a
s
s
i
v
e
_
u
n
i
t
 
=
 
o
p
t
i
o
n
s
.
f
o
o
t
_
e
n
t
r
y
.
i
s
_
p
a
s
s
i
v
e
_
u
n
i
t
(
)
;
 
 
 
 
 
 
 
 
/
/
 
E
v
e
r
y
 
n
e
i
g
h
b
o
u
r
 
o
f
 
a
n
 
i
n
t
e
r
i
o
r
 
c
e
l
l
 
i
s
 
a
l
l
o
c
a
t
e
d
.
 
 
 
 
 
 
 
 
l
e
t
 
i
n
t
e
r
i
o
r
_
c
e
l
l
s
 
=
 
o
p
t
i
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
:
:
i
n
t
e
r
i
o
r
_
c
e
l
l
s
)
;
 
 
 
 
 
 
 
 
/
/
 
-
-
-
 
M
a
i
n
 
l
o
o
p
 
-
-
-
 
 
 
 
 
 
 
 
l
e
t
 
t
a
i
l
 
=
 
'
s
e
a
r
c
h
:
 
l
o
o
p
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
x
 
=
 
c
u
r
r
e
n
t
.
x
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
y
 
=
 
c
u
r
r
e
n
t
.
y
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
_
i
d
x
 
=
 
c
y
 
a
s
 
u
s
i
z
e
 
*
 
w
 
+
 
c
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
u
r
_
c
e
l
l
 
=
 
g
r
i
d
.
c
e
l
l
(
c
x
,
 
c
y
)
.
u
n
w
r
a
p
_
o
r
(
&
D
E
F
A
U
L
T
_
B
L
O
C
K
E
D
_
C
E
L
L
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
U
s
e
 
t
h
e
 
p
u
s
h
-
t
i
m
e
 
l
a
y
e
r
 
f
l
a
g
 
c
a
r
r
i
e
d
 
o
n
 
t
h
e
 
n
o
d
e
,
 
m
a
t
c
h
i
n
g
 
g
a
m
e
m
d
.
e
x
e
:
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
l
a
y
e
r
 
i
s
 
d
e
c
i
d
e
d
 
o
n
c
e
 
a
t
 
p
u
s
h
-
t
i
m
e
 
f
r
o
m
 
p
r
e
d
e
c
e
s
s
o
r
.
h
e
i
g
h
t
 
v
s
 
t
h
i
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
e
l
l
,
 
n
e
v
e
r
 
r
e
-
d
e
r
i
v
e
d
 
f
r
o
m
 
t
h
e
 
n
o
d
e
'
s
 
o
w
n
 
h
e
i
g
h
t
 
a
t
 
p
o
p
.
 
R
e
-
d
e
r
i
v
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
i
v
e
r
g
e
d
 
a
t
 
b
r
i
d
g
e
h
e
a
d
 
t
r
a
n
s
i
t
i
o
n
 
c
e
l
l
s
 
w
h
e
n
 
c
o
m
p
u
t
e
_
n
e
i
g
h
b
o
r
_
h
e
i
g
h
t
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
o
l
l
a
p
s
e
d
 
t
o
 
g
r
o
u
n
d
_
l
e
v
e
l
 
b
u
t
 
t
h
e
 
p
r
e
d
e
c
e
s
s
o
r
 
w
a
s
 
s
t
i
l
l
 
h
i
g
h
 
e
n
o
u
g
h
 
t
o
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
s
e
l
e
c
t
 
t
h
e
 
b
r
i
d
g
e
 
a
r
r
a
y
s
 
—
 
c
a
u
s
i
n
g
 
r
e
c
o
n
s
t
r
u
c
t
_
p
a
t
h
_
d
u
a
l
 
t
o
 
r
e
a
d
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
u
s
i
z
e
:
:
M
A
X
 
f
r
o
m
 
t
h
e
 
w
r
o
n
g
 
c
a
m
e
_
f
r
o
m
 
a
r
r
a
y
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
o
n
_
b
r
i
d
g
e
 
=
 
c
u
r
r
e
n
t
.
o
n
_
b
r
i
d
g
e
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
N
o
 
c
l
o
s
e
-
a
t
-
p
o
p
 
a
n
d
 
n
o
 
s
t
a
l
e
-
d
u
p
l
i
c
a
t
e
 
s
k
i
p
:
 
e
v
e
r
y
 
(
c
e
l
l
,
 
l
a
y
e
r
)
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
i
s
 
s
t
a
m
p
e
d
 
c
l
o
s
e
d
 
w
h
e
n
 
i
t
s
 
n
o
d
e
 
i
s
 
c
r
e
a
t
e
d
,
 
s
o
 
t
h
e
 
o
p
e
n
 
s
e
t
 
c
a
n
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
n
e
v
e
r
 
h
o
l
d
 
t
w
o
 
n
o
d
e
s
 
f
o
r
 
t
h
e
 
s
a
m
e
 
(
c
e
l
l
,
 
l
a
y
e
r
)
.
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
e
x
p
a
n
d
e
d
 
>
=
 
M
A
X
_
S
E
A
R
C
H
_
N
O
D
E
S
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
w
a
r
n
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
A
*
 
s
e
a
r
c
h
 
e
x
h
a
u
s
t
e
d
 
{
}
 
n
o
d
e
s
 
w
i
t
h
o
u
t
 
f
i
n
d
i
n
g
 
p
a
t
h
 
f
r
o
m
 
(
{
}
,
{
}
)
 
t
o
 
(
{
}
,
{
}
)
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
M
A
X
_
S
E
A
R
C
H
_
N
O
D
E
S
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
.
1
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
o
a
l
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
o
a
l
.
1
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
S
e
a
r
c
h
E
x
h
a
u
s
t
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
G
o
a
l
 
c
h
e
c
k
:
 
c
e
l
l
 
A
N
D
 
h
e
i
g
h
t
 
m
u
s
t
 
m
a
t
c
h
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
(
`
0
x
0
0
4
2
9
D
7
F
.
.
0
x
0
0
4
2
9
D
9
B
`
)
.
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
(
c
x
,
 
c
y
)
 
=
=
 
g
o
a
l
 
&
&
 
c
u
r
r
e
n
t
.
h
e
i
g
h
t
 
=
=
 
g
o
a
l
_
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
e
a
k
 
'
s
e
a
r
c
h
 
c
u
r
r
e
n
t
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
h
e
l
d
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
-
-
-
 
N
e
i
g
h
b
o
r
 
e
x
p
a
n
s
i
o
n
 
-
-
-
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
E
v
e
r
y
 
n
e
i
g
h
b
o
u
r
'
s
 
c
l
o
s
e
d
 
t
e
s
t
 
i
s
 
m
a
d
e
 
f
i
r
s
t
,
 
i
n
t
o
 
o
n
e
 
b
i
t
 
p
e
r
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
i
r
e
c
t
i
o
n
,
 
a
n
d
 
t
h
e
 
n
e
i
g
h
b
o
u
r
s
 
a
s
k
e
d
 
a
b
o
u
t
 
a
r
e
 
t
h
e
n
 
t
a
k
e
n
 
i
n
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
s
c
e
n
d
i
n
g
 
d
i
r
e
c
t
i
o
n
:
 
i
n
 
a
 
f
l
o
o
d
 
m
o
s
t
 
n
e
i
g
h
b
o
u
r
s
 
a
r
e
 
c
l
o
s
e
d
 
i
n
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
 
c
h
a
n
g
i
n
g
 
p
a
t
t
e
r
n
,
 
w
h
i
c
h
 
a
 
b
r
a
n
c
h
 
p
e
r
 
n
e
i
g
h
b
o
u
r
 
m
i
s
p
r
e
d
i
c
t
s
.
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
N
o
t
h
i
n
g
 
a
 
n
e
i
g
h
b
o
u
r
 
b
e
l
o
w
 
d
o
e
s
 
c
h
a
n
g
e
s
 
a
n
o
t
h
e
r
'
s
 
t
e
s
t
:
 
t
h
e
 
o
n
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
l
o
s
e
d
 
b
i
t
 
i
t
 
s
e
t
s
 
i
s
 
i
t
s
 
o
w
n
,
 
a
n
d
 
t
h
e
 
p
l
a
n
e
s
 
a
n
d
 
t
h
e
 
c
u
r
r
e
n
t
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
h
e
i
g
h
t
 
s
t
a
y
 
a
s
 
t
h
e
y
 
a
r
e
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
a
s
k
e
d
,
 
b
r
i
d
g
e
_
l
i
s
t
s
)
 
=
 
e
x
p
a
n
s
i
o
n
_
n
e
i
g
h
b
o
u
r
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
c
x
,
 
c
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
.
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
o
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
p
t
i
o
n
s
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
n
t
e
r
i
o
r
 
=
 
i
n
t
e
r
i
o
r
_
c
e
l
l
s
.
i
s
_
s
o
m
e
_
a
n
d
(
|
c
e
l
l
s
|
 
c
e
l
l
s
.
c
o
n
t
a
i
n
s
(
(
c
x
,
 
c
y
)
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
m
p
a
s
s
 
=
 
s
t
d
:
:
i
t
e
r
:
:
f
r
o
m
_
f
n
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
a
s
k
e
d
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
i
r
 
=
 
a
s
k
e
d
.
t
r
a
i
l
i
n
g
_
z
e
r
o
s
(
)
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
k
e
d
 
&
=
 
a
s
k
e
d
 
-
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
d
x
,
 
d
y
)
 
=
 
D
I
R
E
C
T
I
O
N
_
D
E
L
T
A
S
[
d
i
r
]
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
o
r
d
 
=
 
(
(
i
3
2
:
:
f
r
o
m
(
c
x
)
 
+
 
d
x
)
 
a
s
 
u
1
6
,
 
(
i
3
2
:
:
f
r
o
m
(
c
y
)
 
+
 
d
y
)
 
a
s
 
u
1
6
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
(
d
i
r
,
 
c
o
o
r
d
,
 
b
r
i
d
g
e
_
l
i
s
t
s
 
>
>
 
d
i
r
 
&
 
1
 
!
=
 
0
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
0
x
0
0
4
2
9
D
C
B
.
.
0
x
0
0
4
2
9
E
5
2
:
 
a
f
t
e
r
 
t
h
e
 
c
o
m
p
a
s
s
 
d
i
r
e
c
t
i
o
n
s
,
 
a
 
C
e
l
l
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
w
i
t
h
 
a
 
t
u
b
e
 
s
u
p
p
l
i
e
s
 
i
t
s
 
e
x
i
t
'
s
 
a
c
t
u
a
l
 
C
e
l
l
 
f
r
o
m
 
t
h
e
 
m
a
p
 
t
a
b
l
e
.
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
o
r
d
i
n
a
r
y
 
l
a
y
e
r
,
 
z
o
n
e
,
 
c
l
o
s
e
d
-
l
i
s
t
 
a
n
d
 
F
o
o
t
 
a
d
m
i
s
s
i
o
n
 
f
o
l
l
o
w
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
t
u
b
e
 
=
 
o
p
t
i
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
|
t
e
r
r
a
i
n
|
 
t
e
r
r
a
i
n
.
t
u
b
e
_
a
t
_
c
e
l
l
(
c
x
,
 
c
y
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
|
t
u
b
e
|
 
r
e
s
o
l
v
e
_
e
n
d
p
o
i
n
t
(
t
u
b
e
.
e
x
i
t
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
(
c
o
o
r
d
,
 
c
e
l
l
)
|
 
(
8
,
 
c
o
o
r
d
,
 
i
s
_
a
t
_
b
r
i
d
g
e
_
l
e
v
e
l
(
c
u
r
r
e
n
t
.
h
e
i
g
h
t
,
 
c
e
l
l
)
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
d
i
r
_
i
n
d
e
x
,
 
(
n
x
,
 
n
y
)
,
 
n
e
i
g
h
b
o
r
_
u
s
e
_
b
r
i
d
g
e
)
 
i
n
 
c
o
m
p
a
s
s
.
c
h
a
i
n
(
t
u
b
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
i
r
_
i
n
d
e
x
 
=
=
 
8
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
n
e
i
g
h
b
o
u
r
_
t
e
s
t
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
c
x
,
 
c
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
i
r
_
i
n
d
e
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
.
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
o
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
p
t
i
o
n
s
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
=
=
 
(
t
r
u
e
,
 
n
e
i
g
h
b
o
r
_
u
s
e
_
b
r
i
d
g
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
a
n
 
e
a
r
l
i
e
r
 
n
e
i
g
h
b
o
u
r
 
c
h
a
n
g
e
d
 
t
h
e
 
t
e
s
t
 
o
f
 
d
i
r
e
c
t
i
o
n
 
{
d
i
r
_
i
n
d
e
x
}
"
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
_
i
d
x
 
=
 
n
y
 
a
s
 
u
s
i
z
e
 
*
 
w
 
+
 
n
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
e
r
 
=
 
i
f
 
n
e
i
g
h
b
o
r
_
u
s
e
_
b
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
*
b
r
i
d
g
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
*
g
r
o
u
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
s
_
g
o
a
l
 
=
 
(
n
x
,
 
n
y
)
 
=
=
 
g
o
a
l
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
t
u
b
e
 
c
a
n
 
l
e
a
d
 
t
o
 
a
 
c
e
l
l
 
j
u
s
t
 
c
l
o
s
e
d
 
b
y
 
a
 
c
o
m
p
a
s
s
 
e
d
g
e
 
o
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
a
c
k
 
t
o
 
t
h
e
 
e
n
t
r
a
n
c
e
,
 
a
s
 
a
n
 
a
u
t
o
m
a
t
i
c
 
l
o
w
-
b
r
i
d
g
e
 
s
h
e
l
l
 
d
o
e
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
l
o
s
e
d
 
=
 
i
f
 
i
s
_
g
o
a
l
 
|
|
 
d
i
r
_
i
n
d
e
x
 
=
=
 
8
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
a
y
e
r
.
g
e
t
(
n
_
i
d
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
!
i
n
t
e
r
i
o
r
 
|
|
 
s
e
a
r
c
h
_
c
e
l
l
_
a
l
l
o
c
a
t
e
d
(
o
p
t
i
o
n
s
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
(
n
x
,
 
n
y
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
a
n
 
i
n
t
e
r
i
o
r
 
c
e
l
l
'
s
 
n
e
i
g
h
b
o
u
r
 
(
{
n
x
}
,
{
n
y
}
)
 
i
s
 
a
l
l
o
c
a
t
e
d
"
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
!
i
n
t
e
r
i
o
r
 
&
&
 
!
s
e
a
r
c
h
_
c
e
l
l
_
a
l
l
o
c
a
t
e
d
(
o
p
t
i
o
n
s
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
(
n
x
,
 
n
y
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
i
n
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
e
i
g
h
b
o
r
_
c
e
l
l
 
=
 
g
r
i
d
.
c
e
l
l
(
n
x
,
 
n
y
)
.
u
n
w
r
a
p
_
o
r
(
&
D
E
F
A
U
L
T
_
B
L
O
C
K
E
D
_
C
E
L
L
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
C
o
m
p
u
t
e
 
w
h
a
t
 
h
e
i
g
h
t
 
t
h
e
 
N
E
W
 
n
o
d
e
 
c
a
r
r
i
e
s
 
f
o
r
w
a
r
d
 
(
s
e
p
a
r
a
t
e
 
c
o
m
p
u
t
a
t
i
o
n
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
e
i
g
h
b
o
r
_
h
e
i
g
h
t
 
=
 
c
o
m
p
u
t
e
_
n
o
d
e
_
h
e
i
g
h
t
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
.
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
c
u
r
_
c
e
l
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
e
i
g
h
b
o
r
_
c
e
l
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
[
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
(
(
c
x
,
 
c
y
)
,
 
c
u
r
_
c
e
l
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
r
r
e
c
t
e
d
_
d
e
c
k
(
(
n
x
,
 
n
y
)
,
 
n
e
i
g
h
b
o
r
_
c
e
l
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
]
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
O
r
i
g
i
n
a
l
4
2
9
E
5
4
.
.
4
2
9
E
A
F
 
e
x
e
m
p
t
s
 
s
t
r
u
c
t
u
r
a
l
 
d
e
c
k
 
c
a
n
d
i
d
a
t
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
f
r
o
m
 
t
h
e
 
o
r
d
i
n
a
r
y
 
z
o
n
e
 
c
o
m
p
a
r
i
s
o
n
.
 
T
h
e
 
s
i
g
n
e
d
-
h
e
i
g
h
t
/
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
p
r
e
d
i
c
a
t
e
 
i
s
 
e
x
e
c
u
t
e
d
 
i
n
 
a
s
t
a
r
_
s
t
r
u
c
t
u
r
a
l
_
h
e
i
g
h
t
.
j
s
o
n
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
0
x
0
0
4
2
9
E
7
F
.
.
0
x
0
0
4
2
9
E
C
1
:
 
a
 
g
r
o
u
n
d
 
c
a
n
d
i
d
a
t
e
 
p
a
s
s
e
s
 
w
h
e
n
 
i
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
z
o
n
e
 
i
s
 
m
a
r
k
e
d
 
o
r
 
C
e
l
l
+
0
x
1
2
2
 
i
s
 
n
o
n
z
e
r
o
 
(
`
H
i
e
r
a
r
c
h
y
G
a
t
e
`
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
g
a
t
e
)
 
=
 
o
p
t
i
o
n
s
.
h
i
e
r
a
r
c
h
y
_
g
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
n
e
i
g
h
b
o
r
_
u
s
e
_
b
r
i
d
g
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
g
a
t
e
.
a
l
l
o
w
s
(
n
x
,
 
n
y
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
i
n
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
c
l
o
s
e
d
 
c
a
n
d
i
d
a
t
e
 
(
`
0
x
0
0
4
2
9
E
C
7
.
.
0
x
0
0
4
2
9
F
3
1
`
)
,
 
b
y
 
n
o
w
 
o
n
l
y
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
g
o
a
l
 
o
r
 
t
u
b
e
 
e
x
i
t
,
 
i
s
 
p
a
s
s
e
d
 
o
v
e
r
 
u
n
l
e
s
s
 
i
t
s
 
n
o
d
e
'
s
 
g
 
i
s
 
a
t
 
l
e
a
s
t
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
u
r
r
e
n
t
 
g
 
p
l
u
s
 
1
.
0
0
9
.
 
T
h
e
n
 
t
h
e
 
c
l
a
s
s
 
a
n
d
 
e
d
g
e
 
c
o
s
t
 
a
r
e
 
a
s
k
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
u
t
 
a
 
c
l
o
s
e
d
 
c
e
l
l
 
n
e
v
e
r
 
g
e
t
s
 
a
 
s
e
c
o
n
d
 
n
o
d
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
(
`
0
x
0
0
4
2
9
F
F
3
.
.
0
x
0
0
4
2
A
0
1
8
`
)
,
 
s
o
 
t
h
e
 
g
o
a
l
 
i
s
 
a
s
k
e
d
 
a
g
a
i
n
 
o
n
l
y
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
f
o
r
 
t
h
e
 
b
l
o
c
k
e
d
-
g
o
a
l
 
t
a
i
l
 
b
e
l
o
w
.
 
R
e
s
i
d
u
a
l
:
 
g
a
m
e
m
d
 
a
s
k
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
o
o
t
+
1
A
C
 
(
`
0
x
0
0
4
2
9
F
5
4
`
)
 
a
n
d
 
t
h
e
 
e
d
g
e
 
c
o
s
t
 
(
`
0
x
0
0
4
2
9
F
8
A
`
,
 
w
h
o
s
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
l
a
s
s
-
2
 
c
h
a
i
n
 
w
a
l
k
 
l
o
o
k
s
 
c
e
l
l
s
 
u
p
)
 
a
b
o
u
t
 
e
v
e
r
y
 
r
e
t
r
i
e
d
 
c
e
l
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
n
d
 
k
e
e
p
s
 
o
n
l
y
 
a
 
r
e
f
u
s
e
d
 
g
o
a
l
'
s
 
c
l
a
s
s
.
 
H
e
r
e
 
o
n
l
y
 
t
h
e
 
g
o
a
l
 
i
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
s
k
e
d
 
o
n
 
c
o
m
p
a
s
s
 
e
d
g
e
s
,
 
a
n
d
 
o
n
l
y
 
F
o
o
t
+
1
A
C
.
 
T
h
e
 
d
i
s
c
a
r
d
e
d
 
a
n
s
w
e
r
s
'
 
o
n
l
y
 
l
a
s
t
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
e
f
f
e
c
t
 
i
s
 
t
h
e
 
s
h
a
r
e
d
 
D
u
m
m
y
 
c
e
l
l
'
s
 
c
o
o
r
d
i
n
a
t
e
 
w
o
r
d
s
,
 
w
h
i
c
h
 
a
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
l
o
o
k
u
p
 
o
f
 
a
n
 
o
f
f
-
m
a
p
 
c
e
l
l
 
s
t
a
m
p
s
.
 
T
r
i
g
g
e
r
:
 
a
 
r
e
t
r
i
e
d
 
c
l
o
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
o
m
p
a
s
s
 
c
a
n
d
i
d
a
t
e
 
w
h
o
s
e
 
F
o
o
t
+
1
A
C
 
o
r
 
c
h
a
i
n
 
w
a
l
k
 
r
e
a
d
s
 
a
n
 
o
f
f
-
m
a
p
 
c
e
l
l
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
E
f
f
e
c
t
:
 
t
h
e
 
D
u
m
m
y
 
k
e
e
p
s
 
a
n
 
o
l
d
e
r
 
s
t
a
m
p
.
 
F
r
e
q
u
e
n
c
y
:
 
o
n
l
y
 
n
e
a
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
m
a
p
 
e
d
g
e
s
,
 
t
h
e
 
o
n
l
y
 
p
l
a
c
e
 
a
 
l
o
o
k
u
p
 
l
e
a
v
e
s
 
t
h
e
 
m
a
p
.
 
D
o
w
n
s
t
r
e
a
m
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
i
s
k
:
 
o
n
l
y
 
a
 
l
a
t
e
r
 
r
e
a
d
 
o
f
 
t
h
e
 
D
u
m
m
y
'
s
 
c
o
o
r
d
i
n
a
t
e
s
 
w
i
t
h
o
u
t
 
i
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
o
w
n
 
l
o
o
k
u
p
,
 
a
s
 
r
e
c
o
r
d
e
d
 
f
o
r
 
t
h
e
 
b
a
t
c
h
e
d
 
s
e
a
r
c
h
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
(
`
m
o
v
e
m
e
n
t
:
:
p
a
t
h
_
b
a
t
c
h
`
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
c
l
o
s
e
d
.
i
s
_
s
o
m
e
_
a
n
d
(
|
d
e
s
c
r
i
p
t
o
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
!
c
l
o
s
e
d
_
c
a
n
d
i
d
a
t
e
_
r
e
t
r
i
e
d
(
d
e
s
c
r
i
p
t
o
r
.
g
,
 
c
u
r
r
e
n
t
.
g
_
c
o
s
t
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
i
n
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
O
r
i
g
i
n
a
l
4
2
9
F
5
4
 
c
a
l
l
s
 
t
h
e
 
c
o
m
p
l
e
t
e
 
F
o
o
t
+
1
A
C
 
f
o
r
 
e
v
e
r
y
 
r
e
a
c
h
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
n
e
i
g
h
b
o
r
;
 
i
t
s
 
c
l
a
s
s
 
i
s
 
t
h
e
 
o
n
l
y
 
t
e
r
r
a
i
n
 
a
n
d
 
o
b
j
e
c
t
 
v
e
r
d
i
c
t
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
I
n
 
p
a
r
t
i
c
u
l
a
r
,
 
C
a
p
t
u
r
e
/
N
a
v
C
o
m
 
m
a
y
 
a
d
m
i
t
 
a
 
b
u
i
l
d
i
n
g
 
t
h
a
t
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
s
t
a
t
i
c
 
P
a
t
h
G
r
i
d
 
c
l
o
s
e
s
.
 
4
2
9
F
E
A
 
t
e
s
t
s
 
T
H
I
S
 
c
l
a
s
s
 
b
e
f
o
r
e
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
l
o
c
k
e
d
-
g
o
a
l
 
t
a
i
l
4
2
A
1
7
D
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
s
t
_
c
l
a
s
s
 
=
 
o
p
t
i
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
o
o
t
_
e
n
t
r
y
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
l
a
s
s
i
f
y
(
S
e
a
r
c
h
E
n
t
r
y
Q
u
e
r
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
r
o
m
:
 
S
o
m
e
(
(
c
x
,
 
c
y
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
a
n
d
i
d
a
t
e
:
 
S
e
a
r
c
h
E
n
t
r
y
C
a
n
d
i
d
a
t
e
:
:
C
o
p
i
e
d
C
o
o
r
d
(
(
n
x
,
 
n
y
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
i
r
e
c
t
i
o
n
:
 
d
i
r
_
i
n
d
e
x
 
a
s
 
i
3
2
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
t
h
_
h
e
i
g
h
t
:
 
i
3
2
:
:
f
r
o
m
(
c
u
r
r
e
n
t
.
h
e
i
g
h
t
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
_
e
r
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
E
n
t
r
y
U
n
a
v
a
i
l
a
b
l
e
)
?
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
c
o
s
t
_
c
l
a
s
s
 
>
=
 
7
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
I
m
p
a
s
s
a
b
l
e
-
d
e
s
t
i
n
a
t
i
o
n
 
a
b
o
r
t
.
 
W
h
e
n
 
t
h
e
 
g
o
a
l
 
c
e
l
l
 
i
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
f
u
s
e
d
 
a
n
d
 
t
h
e
 
s
e
a
r
c
h
 
h
a
s
 
r
e
a
c
h
e
d
 
a
 
c
e
l
l
 
a
d
j
a
c
e
n
t
 
t
o
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
i
t
,
 
g
a
m
e
m
d
 
l
e
a
v
e
s
 
t
h
e
 
m
a
i
n
 
l
o
o
p
 
i
m
m
e
d
i
a
t
e
l
y
 
a
n
d
 
d
r
o
p
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
i
n
t
o
 
t
h
e
 
s
u
c
c
e
s
s
 
t
a
i
l
 
—
 
"
w
a
l
k
 
a
s
 
c
l
o
s
e
 
t
o
 
t
h
e
 
b
l
o
c
k
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
a
r
g
e
t
 
a
s
 
y
o
u
 
c
a
n
"
.
 
T
h
e
 
t
a
i
l
 
a
d
d
i
t
i
o
n
a
l
l
y
 
r
e
q
u
i
r
e
s
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
b
o
r
t
i
n
g
 
n
o
d
e
 
t
o
 
b
e
 
a
t
 
l
e
a
s
t
 
o
n
e
 
r
e
a
l
 
s
t
e
p
 
f
r
o
m
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
s
t
a
r
t
 
(
d
e
p
t
h
 
2
,
 
`
0
x
0
0
4
2
A
3
F
8
`
)
,
 
s
o
 
a
 
s
t
a
r
t
-
a
d
j
a
c
e
n
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
l
o
c
k
e
d
 
g
o
a
l
 
f
a
i
l
s
 
o
u
t
r
i
g
h
t
.
 
A
 
`
P
a
s
s
i
v
e
=
`
 
U
n
i
t
 
n
e
v
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
a
k
e
s
 
i
t
 
(
`
0
x
0
0
4
2
A
1
8
3
`
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
(
n
x
,
 
n
y
)
 
=
=
 
g
o
a
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
p
a
s
s
i
v
e
_
u
n
i
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
b
l
o
c
k
e
d
_
g
o
a
l
_
h
e
i
g
h
t
_
m
a
t
c
h
e
s
(
c
u
r
r
e
n
t
.
h
e
i
g
h
t
,
 
g
o
a
l
_
h
e
i
g
h
t
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
c
_
i
d
x
 
=
=
 
s
t
a
r
t
_
i
d
x
 
&
&
 
o
n
_
b
r
i
d
g
e
 
=
=
 
s
t
a
r
t
_
o
n
_
b
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
S
e
a
r
c
h
E
x
h
a
u
s
t
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
e
a
k
 
'
s
e
a
r
c
h
 
c
u
r
r
e
n
t
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
i
n
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
c
l
o
s
e
d
.
i
s
_
s
o
m
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
t
i
n
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
e
d
g
e
 
=
 
i
f
 
d
i
r
_
i
n
d
e
x
 
=
=
 
8
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
0
x
0
0
4
2
9
F
A
3
.
.
0
x
0
0
4
2
9
F
E
6
:
 
a
 
t
u
b
e
 
c
o
s
t
s
 
t
h
e
 
C
h
e
b
y
s
h
e
v
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
i
s
t
a
n
c
e
 
b
e
t
w
e
e
n
 
i
t
s
 
c
e
l
l
s
,
 
w
i
t
h
 
n
o
 
c
o
m
p
a
s
s
 
m
o
d
i
f
i
e
r
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
3
2
:
:
f
r
o
m
(
c
x
.
a
b
s
_
d
i
f
f
(
n
x
)
.
m
a
x
(
c
y
.
a
b
s
_
d
i
f
f
(
n
y
)
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
t
r
a
i
n
 
(
`
I
s
T
r
a
i
n
=
`
,
 
g
a
t
e
 
b
y
t
e
 
s
e
t
 
a
t
 
`
0
x
0
0
4
2
9
C
7
9
`
)
 
t
a
k
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
l
a
s
s
 
0
 
f
o
r
 
e
v
e
r
y
 
a
d
m
i
t
t
e
d
 
c
l
a
s
s
 
(
`
0
x
0
0
4
2
9
F
5
C
.
.
0
x
0
0
4
2
9
F
6
9
`
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
s
t
_
c
l
a
s
s
 
=
 
i
f
 
t
r
a
i
n
.
i
s
_
s
o
m
e
(
)
 
{
 
0
 
}
 
e
l
s
e
 
{
 
c
o
s
t
_
c
l
a
s
s
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
e
d
g
e
 
c
o
s
t
 
(
`
A
S
t
a
r
_
c
o
m
p
u
t
e
_
e
d
g
e
_
c
o
s
t
 
@
 
0
x
0
0
4
2
9
8
3
0
`
)
 
i
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
u
i
l
t
 
f
r
o
m
 
t
h
i
s
 
c
l
a
s
s
 
(
b
a
s
e
 
t
a
b
l
e
 
`
0
x
0
0
8
1
8
7
0
C
`
)
,
 
t
h
e
 
c
o
d
e
-
2
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
l
o
c
k
e
r
 
o
v
e
r
r
i
d
e
,
 
t
h
e
 
`
C
e
l
l
C
l
a
s
s
+
0
x
1
4
0
 
&
 
0
x
4
0
0
0
0
`
 
m
a
r
k
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
d
o
r
m
a
n
t
 
`
P
a
t
h
f
i
n
d
e
r
C
l
a
s
s
+
0
x
0
1
`
 
b
r
i
d
g
e
-
f
l
a
n
k
 
t
e
r
m
 
a
n
d
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
i
r
e
c
t
i
o
n
 
t
i
e
b
r
e
a
k
s
 
a
t
 
`
0
x
0
0
8
1
8
7
2
C
`
.
 
N
o
 
l
a
n
d
 
r
o
w
 
e
n
t
e
r
s
 
i
t
:
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
c
l
a
s
s
e
s
 
r
e
a
d
 
t
h
e
 
r
o
w
 
o
n
l
y
 
a
s
 
p
a
s
s
a
b
i
l
i
t
y
 
(
U
n
i
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
`
0
x
0
0
7
3
F
A
B
5
`
,
 
I
n
f
a
n
t
r
y
 
`
0
x
0
0
5
1
C
7
5
0
`
)
,
 
a
n
s
w
e
r
i
n
g
 
7
 
f
o
r
 
z
e
r
o
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
S
t
e
p
 
c
o
s
t
 
—
 
u
n
i
f
o
r
m
 
a
c
r
o
s
s
 
a
l
l
 
8
 
c
o
m
p
a
s
s
 
d
i
r
e
c
t
i
o
n
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
 
c
h
e
c
k
s
 
o
n
l
y
 
t
h
e
 
d
e
s
t
i
n
a
t
i
o
n
 
t
h
r
o
u
g
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
C
a
n
_
E
n
t
e
r
_
C
e
l
l
.
 
P
a
t
h
f
i
n
d
e
r
C
l
a
s
s
+
0
x
0
1
 
i
s
 
c
o
n
s
t
r
u
c
t
o
r
-
z
e
r
o
 
a
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
h
a
s
 
n
o
 
r
e
t
a
i
l
 
w
r
i
t
e
r
,
 
s
o
 
t
h
e
 
d
o
r
m
a
n
t
 
b
r
i
d
g
e
-
f
l
a
n
k
 
b
l
o
c
k
 
d
o
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
n
o
t
 
i
n
s
p
e
c
t
 
e
i
t
h
e
r
 
c
a
r
d
i
n
a
l
 
b
e
s
i
d
e
 
a
 
d
i
a
g
o
n
a
l
 
d
e
s
t
i
n
a
t
i
o
n
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
N
o
 
h
e
i
g
h
t
 
t
e
r
m
.
 
`
A
S
t
a
r
_
c
o
m
p
u
t
e
_
e
d
g
e
_
c
o
s
t
`
 
m
u
l
t
i
p
l
i
e
s
 
b
y
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
e
x
a
c
t
l
y
 
f
o
u
r
 
t
h
i
n
g
s
 
—
 
t
h
e
 
c
l
a
s
s
 
b
a
s
e
,
 
t
h
e
 
c
o
d
e
-
2
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
l
o
c
k
e
r
-
p
r
e
d
i
c
t
i
o
n
 
o
v
e
r
r
i
d
e
,
 
`
4
.
0
`
 
w
h
e
n
 
t
h
e
 
d
e
s
t
i
n
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
a
r
r
i
e
s
 
`
C
e
l
l
C
l
a
s
s
+
0
x
1
4
0
 
&
 
0
x
4
0
0
0
0
`
 
(
t
h
e
 
s
e
a
r
c
h
-
s
c
o
p
e
d
 
b
r
i
d
g
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
m
a
r
k
e
r
,
 
a
p
p
l
i
e
d
 
b
e
l
o
w
)
,
 
a
n
d
 
t
h
e
 
d
o
r
m
a
n
t
 
f
l
a
n
k
 
t
e
r
m
 
—
 
a
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
`
A
S
t
a
r
_
m
a
i
n
_
l
o
o
p
`
 
a
d
d
s
 
o
n
l
y
 
t
h
e
 
d
i
r
e
c
t
i
o
n
 
t
i
e
b
r
e
a
k
 
a
n
d
 
o
n
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
`
F
M
U
L
`
 
b
y
 
`
P
a
t
h
f
i
n
d
e
r
C
l
a
s
s
+
0
x
0
4
`
.
 
I
t
s
 
s
e
v
e
n
 
r
e
a
d
s
 
o
f
 
t
h
e
 
c
e
l
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
l
e
v
e
l
 
b
y
t
e
 
`
+
0
x
1
1
B
`
 
a
l
l
 
f
e
e
d
 
t
h
e
 
b
r
i
d
g
e
/
l
a
y
e
r
 
s
e
l
e
c
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
n
e
v
e
r
 
a
 
c
o
s
t
.
 
A
 
×
4
 
o
n
 
h
e
i
g
h
t
 
c
h
a
n
g
e
 
w
o
u
l
d
 
h
a
v
e
 
m
a
d
e
 
e
v
e
r
y
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
a
m
p
 
s
t
e
p
 
c
o
s
t
 
a
s
 
m
u
c
h
 
a
s
 
f
o
u
r
 
f
l
a
t
 
o
n
e
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
o
s
t
 
=
 
C
L
A
S
S
_
B
A
S
E
[
u
s
i
z
e
:
:
f
r
o
m
(
c
o
s
t
_
c
l
a
s
s
)
]
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
c
l
a
s
s
'
s
 
c
o
d
e
-
2
 
m
u
l
t
i
p
l
i
e
r
;
 
t
h
e
 
r
e
c
e
i
v
e
r
 
w
a
l
k
s
 
t
h
e
 
c
h
a
i
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
o
n
 
t
h
e
 
l
i
s
t
 
t
h
e
 
c
l
a
s
s
 
w
a
s
 
a
s
k
e
d
 
a
b
o
u
t
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
c
o
s
t
_
c
l
a
s
s
 
=
=
 
2
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
l
i
s
t
 
=
 
i
f
 
n
e
i
g
h
b
o
r
_
u
s
e
_
b
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
B
r
i
d
g
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
G
r
o
u
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
 
*
=
 
c
o
d
e
2
_
m
u
l
t
i
p
l
i
e
r
(
u
r
g
e
n
c
y
,
 
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
p
t
i
o
n
s
.
f
o
o
t
_
e
n
t
r
y
.
c
o
d
e
2
_
c
h
a
i
n
_
j
a
m
s
(
(
n
x
,
 
n
y
)
,
 
l
i
s
t
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
_
e
r
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
E
n
t
r
y
U
n
a
v
a
i
l
a
b
l
e
)
?
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
 
=
 
a
p
p
l
y
_
s
e
a
r
c
h
_
m
a
r
k
e
r
_
c
o
s
t
(
c
o
s
t
,
 
m
a
r
k
e
r
_
o
v
e
r
l
a
y
,
 
(
n
x
,
 
n
y
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
m
p
a
s
s
_
e
d
g
e
_
c
o
s
t
(
c
o
s
t
,
 
d
i
r
_
i
n
d
e
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
g
_
c
o
s
t
,
 
f
_
c
o
s
t
)
 
=
 
n
o
d
e
_
c
o
s
t
s
(
c
u
r
r
e
n
t
.
g
_
c
o
s
t
,
 
e
d
g
e
,
 
(
n
x
,
 
n
y
)
,
 
r
e
q
u
e
s
t
e
d
_
g
o
a
l
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
N
o
d
e
 
c
r
e
a
t
i
o
n
.
 
g
a
m
e
m
d
 
s
t
a
m
p
s
 
t
h
e
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
'
s
 
c
l
o
s
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
r
r
a
y
 
a
n
d
 
r
e
c
o
r
d
s
 
g
 
a
t
 
t
h
i
s
 
p
o
i
n
t
 
a
n
d
 
n
e
v
e
r
 
r
e
v
i
s
i
t
s
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
e
l
l
,
 
s
o
 
g
 
i
s
 
w
r
i
t
e
-
o
n
c
e
 
a
n
d
 
t
h
e
r
e
 
i
s
 
n
o
 
r
e
l
a
x
a
t
i
o
n
:
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
o
u
t
e
 
t
h
a
t
 
d
i
s
c
o
v
e
r
s
 
a
 
c
e
l
l
 
f
i
r
s
t
 
o
w
n
s
 
i
t
.
 
T
h
e
 
c
l
o
s
e
d
 
t
e
s
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
f
o
r
 
t
h
i
s
 
(
c
e
l
l
,
 
l
a
y
e
r
)
 
a
l
r
e
a
d
y
 
r
a
n
 
a
b
o
v
e
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
l
a
y
e
r
 
=
 
i
f
 
n
e
i
g
h
b
o
r
_
u
s
e
_
b
r
i
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
*
b
r
i
d
g
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
*
g
r
o
u
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
a
y
e
r
.
s
e
t
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
_
i
d
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
P
a
t
h
D
e
s
c
r
i
p
t
o
r
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
e
n
t
:
 
e
n
c
o
d
e
_
f
r
o
m
(
c
_
i
d
x
,
 
o
n
_
b
r
i
d
g
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
:
 
n
e
i
g
h
b
o
r
_
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
:
 
g
_
c
o
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
f
f
e
r
_
c
h
i
l
d
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
h
e
l
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
p
e
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
A
S
t
a
r
N
o
d
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
_
c
o
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
_
c
o
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
x
:
 
n
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
y
:
 
n
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
:
 
n
e
i
g
h
b
o
r
_
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
n
_
b
r
i
d
g
e
:
 
n
e
i
g
h
b
o
r
_
u
s
e
_
b
r
i
d
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
(
S
o
m
e
(
g
a
t
e
)
,
 
S
o
m
e
(
p
r
o
g
r
e
s
s
)
)
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
o
p
t
i
o
n
s
.
h
i
e
r
a
r
c
h
y
_
g
a
t
e
,
 
p
r
o
g
r
e
s
s
.
a
s
_
d
e
r
e
f
_
m
u
t
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
a
t
e
.
a
d
v
a
n
c
e
(
p
r
o
g
r
e
s
s
,
 
(
n
x
,
 
n
y
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
a
n
d
e
d
 
+
=
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
e
x
p
a
n
d
e
d
.
i
s
_
m
u
l
t
i
p
l
e
_
o
f
(
P
R
O
G
R
E
S
S
_
S
T
R
I
D
E
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
o
p
t
i
o
n
s
.
f
o
o
t
_
e
n
t
r
y
.
k
e
e
p
s
_
s
e
a
r
c
h
i
n
g
(
e
x
p
a
n
d
e
d
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
S
t
o
p
p
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
r
e
n
t
 
=
 
n
e
x
t
_
n
o
d
e
(
h
e
l
d
,
 
o
p
e
n
)
.
o
k
_
o
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
S
e
a
r
c
h
E
x
h
a
u
s
t
e
d
)
?
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
0
x
0
0
4
2
A
3
F
8
 
r
e
f
u
s
e
s
 
a
 
p
a
t
h
 
w
i
t
h
 
j
u
s
t
 
t
h
e
 
r
o
o
t
 
d
e
s
c
r
i
p
t
o
r
.
 
D
i
s
t
i
n
c
t
 
 
 
 
 
 
 
 
/
/
 
i
n
p
u
t
 
c
o
o
r
d
i
n
a
t
e
s
 
m
a
y
 
p
o
i
n
t
 
t
o
 
t
h
e
 
s
a
m
e
 
m
a
p
 
s
l
o
t
.
 
 
 
 
 
 
 
 
i
f
 
e
x
p
a
n
d
e
d
 
=
=
 
R
E
F
U
S
E
D
_
E
X
P
A
N
S
I
O
N
_
C
O
U
N
T
 
|
|
 
e
x
p
a
n
d
e
d
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
S
e
a
r
c
h
E
x
h
a
u
s
t
e
d
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
U
s
e
 
t
h
e
 
t
a
i
l
 
n
o
d
e
'
s
 
p
u
s
h
-
t
i
m
e
 
l
a
y
e
r
 
f
l
a
g
 
(
s
a
m
e
 
v
a
l
u
e
 
c
a
m
e
_
f
r
o
m
 
w
a
s
 
 
 
 
 
 
 
 
/
/
 
k
e
y
e
d
 
o
n
)
.
 
 
 
 
 
 
 
 
O
k
(
r
e
c
o
n
s
t
r
u
c
t
_
p
a
t
h
_
d
u
a
l
(
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
,
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
_
i
d
x
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
_
o
n
_
b
r
i
d
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
t
a
i
l
.
y
 
a
s
 
u
s
i
z
e
 
*
 
w
 
+
 
t
a
i
l
.
x
 
a
s
 
u
s
i
z
e
,
 
 
 
 
 
 
 
 
 
 
 
 
t
a
i
l
.
o
n
_
b
r
i
d
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
w
,
 
 
 
 
 
 
 
 
)
)
 
 
 
 
}
)
;
 
 
 
 
S
E
A
R
C
H
_
S
T
E
P
S
.
w
i
t
h
(
|
s
t
e
p
s
|
 
s
t
e
p
s
.
s
e
t
(
s
t
e
p
s
.
g
e
t
(
)
 
+
 
u
6
4
:
:
f
r
o
m
(
e
x
p
a
n
d
e
d
)
)
)
;
 
 
 
 
f
o
u
n
d
}
/
/
/
 
`
A
S
t
a
r
_
c
o
m
p
u
t
e
_
e
d
g
e
_
c
o
s
t
`
'
s
 
c
l
a
s
s
 
b
a
s
e
s
,
 
t
h
e
 
b
i
n
a
r
y
3
2
 
t
a
b
l
e
 
a
t
 
`
0
x
0
0
8
1
8
7
0
C
`
/
/
/
 
(
r
e
a
d
 
a
t
 
`
0
x
0
0
4
2
9
8
4
8
`
,
 
i
t
s
 
o
n
l
y
 
r
e
a
d
e
r
)
,
 
a
s
 
t
h
e
 
i
n
t
e
g
e
r
s
 
t
h
e
y
 
a
r
e
.
c
o
n
s
t
 
C
L
A
S
S
_
B
A
S
E
:
 
[
i
3
2
;
 
8
]
 
=
 
[
1
,
 
1
0
0
0
,
 
1
,
 
1
,
 
6
0
,
 
2
0
,
 
8
,
 
1
0
_
0
0
0
]
;
/
/
/
 
P
e
r
-
c
e
l
l
 
w
a
l
k
a
b
i
l
i
t
y
 
a
n
d
 
b
r
i
d
g
e
 
m
e
t
a
d
a
t
a
 
f
o
r
 
p
a
t
h
f
i
n
d
i
n
g
.
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
)
]
p
u
b
 
s
t
r
u
c
t
 
P
a
t
h
C
e
l
l
 
{
 
 
 
 
p
u
b
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
:
 
b
o
o
l
,
 
 
 
 
/
/
/
 
T
r
u
e
 
o
n
l
y
 
f
o
r
 
c
e
l
l
s
 
s
t
a
m
p
e
d
 
w
i
t
h
 
t
h
e
 
a
u
t
h
o
r
i
t
a
t
i
v
e
 
h
i
g
h
-
b
r
i
d
g
e
 
s
t
r
u
c
t
u
r
a
l
 
f
l
a
g
.
 
 
 
 
/
/
/
 
R
a
m
p
/
t
r
a
n
s
i
t
i
o
n
 
c
e
l
l
s
 
m
a
y
 
b
e
 
b
r
i
d
g
e
-
w
a
l
k
a
b
l
e
 
f
o
r
 
A
*
 
w
i
t
h
o
u
t
 
b
e
i
n
g
 
s
t
r
u
c
t
u
r
a
l
.
 
 
 
 
p
u
b
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
b
r
i
d
g
e
_
m
a
r
k
e
r
_
0
x
8
0
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
t
r
a
n
s
i
t
i
o
n
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
g
r
o
u
n
d
_
l
e
v
e
l
:
 
u
8
,
 
 
 
 
p
u
b
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
:
 
u
8
,
 
 
 
 
/
/
/
 
P
e
r
-
c
e
l
l
 
r
a
m
p
/
s
l
o
p
e
 
i
n
d
e
x
 
(
1
-
2
0
 
=
 
c
a
n
o
n
i
c
a
l
 
r
a
m
p
 
d
i
r
e
c
t
i
o
n
;
 
0
 
=
 
c
l
i
f
f
 
o
r
 
n
o
 
r
a
m
p
)
.
 
 
 
 
/
/
/
 
S
o
u
r
c
e
d
 
f
r
o
m
 
t
h
e
 
T
M
P
 
t
i
l
e
 
`
r
a
m
p
_
t
y
p
e
`
 
b
y
t
e
 
v
i
a
 
`
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
C
e
l
l
.
s
l
o
p
e
_
t
y
p
e
`
.
 
 
 
 
/
/
/
 
R
e
a
d
 
b
y
 
t
h
e
 
A
*
 
h
e
i
g
h
t
-
d
i
f
f
 
l
e
g
a
l
i
t
y
 
g
a
t
e
 
f
o
r
 
d
i
f
f
-
1
 
t
r
a
n
s
i
t
i
o
n
s
.
 
 
 
 
p
u
b
 
s
l
o
p
e
_
t
y
p
e
:
 
u
8
,
 
 
 
 
/
/
/
 
C
e
l
l
C
l
a
s
s
+
0
x
1
1
6
 
e
q
u
i
v
a
l
e
n
t
 
f
o
r
 
l
o
w
 
b
r
i
d
g
e
/
t
u
b
e
 
c
e
l
l
s
.
 
 
 
 
p
u
b
 
t
u
b
e
_
i
n
d
e
x
:
 
O
p
t
i
o
n
<
T
u
b
e
I
d
>
,
 
 
 
 
/
/
/
 
T
r
u
e
 
w
h
e
n
 
t
h
i
s
 
c
e
l
l
 
h
a
s
 
a
 
v
a
l
i
d
 
t
u
b
e
 
i
n
d
e
x
 
a
n
d
 
f
i
n
a
l
 
Y
R
 
C
e
l
l
C
l
a
s
s
 
L
a
n
d
T
y
p
e
 
1
0
.
 
 
 
 
p
u
b
 
l
o
w
_
b
r
i
d
g
e
_
t
u
b
e
_
c
e
l
l
:
 
b
o
o
l
,
}
/
/
/
 
S
u
b
-
c
e
l
l
 
b
i
t
s
 
a
n
 
i
n
f
a
n
t
r
y
m
a
n
 
c
a
n
 
a
c
t
u
a
l
l
y
 
s
t
a
n
d
 
i
n
.
/
/
/
/
/
/
 
R
e
t
a
i
l
 
t
e
r
r
a
i
n
 
o
b
j
e
c
t
s
 
w
r
i
t
e
 
o
n
l
y
 
s
u
b
-
c
e
l
l
s
 
2
/
3
/
4
 
i
n
t
o
 
t
h
e
 
g
r
o
u
n
d
 
o
c
c
u
p
a
t
i
o
n
/
/
/
 
p
l
a
n
e
,
 
a
n
d
 
t
h
e
 
i
n
f
a
n
t
r
y
 
c
e
l
l
-
e
n
t
r
y
 
g
a
t
e
 
r
e
f
u
s
e
s
 
t
h
e
 
c
e
l
l
 
o
n
l
y
 
w
h
e
n
 
*
*
a
l
l
/
/
/
 
t
h
r
e
e
*
*
 
a
r
e
 
s
e
t
.
 
A
n
y
 
p
a
r
t
i
a
l
 
p
a
t
t
e
r
n
 
l
e
a
v
e
s
 
t
h
e
 
c
e
l
l
 
e
n
t
e
r
a
b
l
e
 
a
n
d
 
t
h
e
/
/
/
 
s
u
b
-
c
e
l
l
 
a
l
l
o
c
a
t
o
r
 
p
i
c
k
s
 
a
 
f
r
e
e
 
s
l
o
t
.
 
S
t
o
c
k
 
`
r
u
l
e
s
m
d
.
i
n
i
`
 
g
i
v
e
s
 
5
6
 
o
f
 
6
0
/
/
/
 
t
e
m
p
e
r
a
t
e
 
t
e
r
r
a
i
n
 
t
y
p
e
s
 
`
T
e
m
p
e
r
a
t
e
O
c
c
u
p
a
t
i
o
n
B
i
t
s
=
4
`
 
(
a
 
s
i
n
g
l
e
 
b
i
t
)
,
 
s
o
 
m
o
s
t
/
/
/
 
t
r
e
e
 
c
e
l
l
s
 
h
o
l
d
 
t
w
o
 
i
n
f
a
n
t
r
y
;
 
o
n
l
y
 
`
=
7
`
 
c
l
o
s
e
s
 
t
h
e
 
c
e
l
l
.
#
[
c
f
g
(
t
e
s
t
)
]
p
u
b
 
c
o
n
s
t
 
I
N
F
A
N
T
R
Y
_
S
U
B
C
E
L
L
_
M
A
S
K
:
 
u
8
 
=
 
0
x
1
C
;
/
/
/
 
W
h
e
t
h
e
r
 
a
 
t
e
r
r
a
i
n
 
o
b
j
e
c
t
 
w
i
t
h
 
t
h
e
s
e
 
c
e
l
l
-
p
l
a
n
e
 
b
i
t
s
 
c
l
o
s
e
s
 
t
h
e
 
c
e
l
l
 
t
o
 
i
n
f
a
n
t
r
y
.
#
[
c
f
g
(
t
e
s
t
)
]
f
n
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
b
l
o
c
k
s
_
i
n
f
a
n
t
r
y
(
c
e
l
l
_
b
i
t
s
:
 
u
8
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
c
e
l
l
_
b
i
t
s
 
&
 
I
N
F
A
N
T
R
Y
_
S
U
B
C
E
L
L
_
M
A
S
K
 
=
=
 
I
N
F
A
N
T
R
Y
_
S
U
B
C
E
L
L
_
M
A
S
K
}
i
m
p
l
 
P
a
t
h
C
e
l
l
 
{
 
 
 
 
p
u
b
 
f
n
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
_
i
f
_
a
n
y
(
&
s
e
l
f
)
 
-
>
 
O
p
t
i
o
n
<
u
8
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
.
t
h
e
n
_
s
o
m
e
(
s
e
l
f
.
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
s
i
g
n
e
d
_
l
e
v
e
l
(
&
s
e
l
f
)
 
-
>
 
i
1
6
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
g
r
o
u
n
d
_
l
e
v
e
l
 
a
s
 
i
8
 
a
s
 
i
1
6
 
 
 
 
}
 
 
 
 
#
[
c
f
g
(
t
e
s
t
)
]
 
 
 
 
p
u
b
 
f
n
 
e
f
f
e
c
t
i
v
e
_
c
e
l
l
_
z
_
f
o
r
_
l
a
y
e
r
(
&
s
e
l
f
,
 
l
a
y
e
r
:
 
M
o
v
e
m
e
n
t
L
a
y
e
r
)
 
-
>
 
u
8
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
l
a
y
e
r
 
{
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
B
r
i
d
g
e
 
=
>
 
s
e
l
f
.
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
_
i
f
_
a
n
y
(
)
.
u
n
w
r
a
p
_
o
r
(
s
e
l
f
.
g
r
o
u
n
d
_
l
e
v
e
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
G
r
o
u
n
d
 
|
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
A
i
r
 
|
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
U
n
d
e
r
g
r
o
u
n
d
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
g
r
o
u
n
d
_
l
e
v
e
l
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
D
e
f
a
u
l
t
 
g
r
o
u
n
d
-
o
n
l
y
 
c
e
l
l
:
 
w
a
l
k
a
b
l
e
,
 
n
o
 
b
r
i
d
g
e
s
,
 
l
e
v
e
l
 
0
.
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
c
o
n
s
t
 
D
E
F
A
U
L
T
_
W
A
L
K
A
B
L
E
_
C
E
L
L
:
 
P
a
t
h
C
e
l
l
 
=
 
P
a
t
h
C
e
l
l
 
{
 
 
 
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
:
 
t
r
u
e
,
 
 
 
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
:
 
f
a
l
s
e
,
 
 
 
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
:
 
f
a
l
s
e
,
 
 
 
 
b
r
i
d
g
e
_
m
a
r
k
e
r
_
0
x
8
0
:
 
f
a
l
s
e
,
 
 
 
 
t
r
a
n
s
i
t
i
o
n
:
 
f
a
l
s
e
,
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
:
 
0
,
 
 
 
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
:
 
0
,
 
 
 
 
s
l
o
p
e
_
t
y
p
e
:
 
0
,
 
 
 
 
t
u
b
e
_
i
n
d
e
x
:
 
N
o
n
e
,
 
 
 
 
l
o
w
_
b
r
i
d
g
e
_
t
u
b
e
_
c
e
l
l
:
 
f
a
l
s
e
,
}
;
/
/
/
 
D
e
f
a
u
l
t
 
b
l
o
c
k
e
d
 
c
e
l
l
:
 
n
o
t
 
w
a
l
k
a
b
l
e
,
 
n
o
 
b
r
i
d
g
e
s
,
 
l
e
v
e
l
 
0
.
c
o
n
s
t
 
D
E
F
A
U
L
T
_
B
L
O
C
K
E
D
_
C
E
L
L
:
 
P
a
t
h
C
e
l
l
 
=
 
P
a
t
h
C
e
l
l
 
{
 
 
 
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
:
 
f
a
l
s
e
,
 
 
 
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
:
 
f
a
l
s
e
,
 
 
 
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
:
 
f
a
l
s
e
,
 
 
 
 
b
r
i
d
g
e
_
m
a
r
k
e
r
_
0
x
8
0
:
 
f
a
l
s
e
,
 
 
 
 
t
r
a
n
s
i
t
i
o
n
:
 
f
a
l
s
e
,
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
:
 
0
,
 
 
 
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
:
 
0
,
 
 
 
 
s
l
o
p
e
_
t
y
p
e
:
 
0
,
 
 
 
 
t
u
b
e
_
i
n
d
e
x
:
 
N
o
n
e
,
 
 
 
 
l
o
w
_
b
r
i
d
g
e
_
t
u
b
e
_
c
e
l
l
:
 
f
a
l
s
e
,
}
;
/// The next state number of a ground walkability plane.
///
/// Every grid takes one, and every change to a plane takes another, so a
/// derived cache over the plane can name the state it read and tell a
/// changed plane from an unchanged one.
fn next_plane_revision() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/
/
/
 
U
n
i
f
i
e
d
 
w
a
l
k
a
b
i
l
i
t
y
 
g
r
i
d
 
f
o
r
 
p
a
t
h
f
i
n
d
i
n
g
.
/
/
/
/
/
/
 
E
a
c
h
 
c
e
l
l
 
s
t
o
r
e
s
 
g
r
o
u
n
d
 
w
a
l
k
a
b
i
l
i
t
y
,
 
b
r
i
d
g
e
 
w
a
l
k
a
b
i
l
i
t
y
,
 
t
r
a
n
s
i
t
i
o
n
 
f
l
a
g
s
,
/
/
/
 
a
n
d
 
h
e
i
g
h
t
 
l
e
v
e
l
s
.
 
A
*
 
r
e
a
d
s
 
o
n
l
y
 
t
h
e
 
h
e
i
g
h
t
s
 
a
n
d
 
b
r
i
d
g
e
 
f
l
a
g
s
,
 
f
o
r
 
i
t
s
 
n
o
d
e
/
/
/
 
h
e
i
g
h
t
s
 
a
n
d
 
c
l
o
s
e
d
 
l
i
s
t
s
;
 
w
h
e
t
h
e
r
 
a
 
c
e
l
l
 
m
a
y
 
b
e
 
e
n
t
e
r
e
d
 
i
s
 
t
h
e
 
F
o
o
t
'
s
/
/
/
 
`
+
0
x
1
A
C
`
 
a
n
s
w
e
r
.
#[derive(Debug, Clone)]
p
u
b
 
s
t
r
u
c
t
 
P
a
t
h
G
r
i
d
 
{
 
 
 
 
c
e
l
l
s
:
 
V
e
c
<
P
a
t
h
C
e
l
l
>
,
 
 
 
 
w
i
d
t
h
:
 
u
1
6
,
 
 
 
 
h
e
i
g
h
t
:
 
u
1
6
,
 
 
 
 
/
/
/
 
P
e
r
-
c
e
l
l
 
t
e
r
r
a
i
n
-
o
b
j
e
c
t
 
s
u
b
-
c
e
l
l
 
o
c
c
u
p
a
t
i
o
n
,
 
a
l
r
e
a
d
y
 
s
h
i
f
t
e
d
 
i
n
t
o
 
 
 
 
/
/
/
 
c
e
l
l
-
p
l
a
n
e
 
b
i
t
s
 
(
`
0
x
0
4
|
0
x
0
8
|
0
x
1
0
`
)
.
 
R
e
t
a
i
l
 
t
e
r
r
a
i
n
 
o
c
c
u
p
a
t
i
o
n
 
i
s
 
a
 
 
 
 
/
/
/
 
s
u
b
-
c
e
l
l
 
m
a
s
k
,
 
n
o
t
 
a
 
w
h
o
l
e
-
c
e
l
l
 
b
l
o
c
k
,
 
a
n
d
 
o
n
l
y
 
i
n
f
a
n
t
r
y
 
r
e
a
d
 
i
t
.
 
 
 
 
/
/
/
 
E
m
p
t
y
 
w
h
e
n
 
t
h
e
 
g
r
i
d
 
w
a
s
 
n
o
t
 
b
u
i
l
t
 
f
r
o
m
 
r
e
s
o
l
v
e
d
 
t
e
r
r
a
i
n
;
 
e
v
e
r
y
 
c
e
l
l
 
t
h
e
n
 
 
 
 
/
/
/
 
r
e
a
d
s
 
0
 
a
n
d
 
i
n
f
a
n
t
r
y
 
f
a
l
l
 
b
a
c
k
 
t
o
 
`
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
`
.
 
 
 
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
:
 
V
e
c
<
u
8
>
,
 
 
 
 
/
/
/
 
`
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
`
 
r
e
c
o
m
p
u
t
e
d
 
a
s
 
i
f
 
t
h
e
 
c
e
l
l
 
h
e
l
d
 
n
o
 
t
e
r
r
a
i
n
 
o
b
j
e
c
t
.
 
 
 
 
/
/
/
 
S
a
m
e
 
e
m
p
t
i
n
e
s
s
 
r
u
l
e
 
a
s
 
`
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
`
.
 
 
 
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
:
 
V
e
c
<
b
o
o
l
>
,
 
 
 
 
/
/
/
 
E
v
e
r
y
 
c
e
l
l
'
s
 
`
g
r
o
u
n
d
_
l
e
v
e
l
`
 
i
n
 
c
e
l
l
 
o
r
d
e
r
,
 
k
e
p
t
 
b
y
 
e
a
c
h
 
c
e
l
l
 
w
r
i
t
e
r
,
 
 
 
 
/
/
/
 
s
o
 
s
i
g
h
t
'
s
 
l
i
n
e
 
o
f
 
s
i
g
h
t
 
b
o
r
r
o
w
s
 
t
h
e
 
p
l
a
n
e
 
 
 
 
/
/
/
 
(
[
`
S
e
l
f
:
:
g
r
o
u
n
d
_
h
e
i
g
h
t
_
g
r
i
d
`
]
)
 
i
n
s
t
e
a
d
 
o
f
 
c
o
p
y
i
n
g
 
i
t
 
p
e
r
 
r
e
v
e
a
l
.
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
s
:
 
V
e
c
<
u
8
>
,
 
 
 
 
/
/
/
 
E
v
e
r
y
 
c
e
l
l
'
s
 
`
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
`
,
 
o
n
e
 
b
i
t
 
p
e
r
 
c
e
l
l
 
i
n
 
c
e
l
l
 
o
r
d
e
r
 
(
b
i
t
 
 
 
 
/
/
/
 
`
i
n
d
e
x
 
%
 
6
4
`
 
o
f
 
w
o
r
d
 
`
i
n
d
e
x
 
/
 
6
4
`
)
,
 
k
e
p
t
 
b
e
s
i
d
e
 
`
g
r
o
u
n
d
_
l
e
v
e
l
s
`
,
 
s
o
 
 
 
 
/
/
/
 
A
*
 
c
h
o
o
s
e
s
 
a
 
c
a
n
d
i
d
a
t
e
'
s
 
c
l
o
s
e
d
 
l
i
s
t
 
f
r
o
m
 
a
 
p
l
a
n
e
 
t
h
a
t
 
s
t
a
y
s
 
i
n
 
t
h
e
 
 
 
 
/
/
/
 
f
a
s
t
e
s
t
 
c
a
c
h
e
s
,
 
r
e
a
d
i
n
g
 
t
h
e
 
l
e
v
e
l
 
o
n
l
y
 
f
o
r
 
a
 
s
t
r
u
c
t
u
r
a
l
 
c
e
l
l
 
 
 
 
/
/
/
 
(
[
`
S
e
l
f
:
:
s
e
l
e
c
t
s
_
b
r
i
d
g
e
_
l
i
s
t
_
a
t
`
]
)
.
 
 
 
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
:
 
V
e
c
<
u
6
4
>
,
    /// The state of the ground walkability plane, as a number. A derived
    /// cache over that plane (the shared goal field,
    /// [`crate::sim::pathfinding::GoalField`]) holds the revision it read
    /// and rebuilds when the plane changes. Every change takes a fresh
    /// number, so two grids with the same number hold the same plane.
    revision: u64,
}

impl PartialEq for PathGrid {
    /// Two grids are equal when they hold the same plane. The revision names
    /// the plane's state for a derived cache over it; it is not part of the
    /// plane, so a grid rebuilt to the same cells equals the one it replaces.
    fn eq(&self, other: &Self) -> bool {
        self.cells == other.cells
            && self.width == other.width
            && self.height == other.height
            && self.terrain_object_cell_bits == other.terrain_object_cell_bits
            && self.ground_walkable_without_terrain_object
                == other.ground_walkable_without_terrain_object
            && self.ground_levels == other.ground_levels
            && self.bridge_structural == other.bridge_structural
    }
}

impl Eq for PathGrid {}
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
,
 
P
a
r
t
i
a
l
E
q
,
 
E
q
)
]
p
u
b
 
s
t
r
u
c
t
 
L
a
y
e
r
e
d
P
a
t
h
S
t
e
p
 
{
 
 
 
 
p
u
b
 
r
x
:
 
u
1
6
,
 
 
 
 
p
u
b
 
r
y
:
 
u
1
6
,
 
 
 
 
p
u
b
 
l
a
y
e
r
:
 
M
o
v
e
m
e
n
t
L
a
y
e
r
,
 
 
 
 
/
/
/
 
A
c
c
e
p
t
e
d
 
d
e
s
c
r
i
p
t
o
r
 
h
e
i
g
h
t
,
 
p
r
e
s
e
r
v
e
d
 
t
h
r
o
u
g
h
 
r
e
c
o
n
s
t
r
u
c
t
i
o
n
.
 
T
h
i
s
 
i
s
 
 
 
 
/
/
/
 
n
o
t
 
n
e
c
e
s
s
a
r
i
l
y
 
t
h
e
 
c
e
l
l
 
g
r
o
u
n
d
 
l
e
v
e
l
 
o
r
 
a
 
r
e
s
a
m
p
l
e
d
 
b
r
i
d
g
e
 
l
a
y
e
r
.
 
 
 
 
p
a
t
h
_
h
e
i
g
h
t
:
 
i
1
6
,
}
i
m
p
l
 
L
a
y
e
r
e
d
P
a
t
h
S
t
e
p
 
{
 
 
 
 
/
/
/
 
N
a
t
i
v
e
 
`
4
2
A
A
9
0
`
 
c
o
p
i
e
s
 
t
h
i
s
 
d
e
s
c
r
i
p
t
o
r
'
s
 
h
e
i
g
h
t
 
t
o
 
i
t
s
 
o
u
t
g
o
i
n
g
 
e
d
g
e
.
 
 
 
 
/
/
/
 
B
o
t
h
 
f
i
n
i
s
h
i
n
g
 
p
a
s
s
e
s
 
p
r
e
s
e
r
v
e
 
t
h
a
t
 
a
r
r
a
y
 
e
v
e
n
 
w
h
e
n
 
d
i
r
e
c
t
i
o
n
s
 
c
o
m
p
a
c
t
.
 
 
 
 
p
u
b
 
f
n
 
p
a
t
h
_
h
e
i
g
h
t
(
s
e
l
f
)
 
-
>
 
i
1
6
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
a
t
h
_
h
e
i
g
h
t
 
 
 
 
}
}
/
/
/
 
S
h
a
r
e
d
 
s
c
a
l
a
r
 
p
r
o
j
e
c
t
i
o
n
 
u
s
e
d
 
d
u
r
i
n
g
 
m
a
p
 
c
o
n
s
t
r
u
c
t
i
o
n
 
a
n
d
 
s
y
n
c
h
r
o
n
o
u
s
 
R
e
c
a
l
c
.
/
/
/
 
D
e
r
i
v
e
d
 
p
a
t
h
 
s
t
a
t
e
 
i
s
 
s
e
p
a
r
a
t
e
 
f
r
o
m
 
s
t
r
u
c
t
u
r
e
 
o
c
c
u
p
a
n
c
y
 
a
n
d
 
z
o
n
e
 
h
i
s
t
o
r
y
.
/
/
/
 
`
o
v
e
r
l
a
y
s
`
 
s
u
p
p
l
i
e
s
 
t
h
e
 
l
i
v
e
 
b
r
i
d
g
e
 
s
p
r
i
t
e
 
a
 
d
e
c
k
 
w
i
t
h
o
u
t
 
b
i
t
0
x
1
0
0
 
n
e
e
d
s
.
f
n
 
p
r
o
j
e
c
t
_
t
e
r
r
a
i
n
_
p
a
t
h
_
c
e
l
l
(
 
 
 
 
c
e
l
l
:
 
&
c
r
a
t
e
:
:
m
a
p
:
:
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
:
:
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
C
e
l
l
,
 
 
 
 
o
v
e
r
l
a
y
s
:
 
O
p
t
i
o
n
<
&
O
v
e
r
l
a
y
G
r
i
d
>
,
)
 
-
>
 
(
P
a
t
h
C
e
l
l
,
 
u
8
,
 
b
o
o
l
)
 
{
 
 
 
 
l
e
t
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
=
 
c
e
l
l
.
b
r
i
d
g
e
_
f
a
c
t
s
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
 
 
 
 
 
 
 
 
|
|
 
(
c
e
l
l
.
h
a
s
_
b
r
i
d
g
e
_
d
e
c
k
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
c
e
l
l
.
b
r
i
d
g
e
_
l
a
y
e
r
.
a
s
_
r
e
f
(
)
.
i
s
_
s
o
m
e
_
a
n
d
(
|
l
a
y
e
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
a
y
e
r
.
d
i
r
e
c
t
i
o
n
 
=
=
 
c
r
a
t
e
:
:
m
a
p
:
:
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
:
:
B
r
i
d
g
e
D
i
r
e
c
t
i
o
n
:
:
L
o
w
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
c
e
l
l
.
b
r
i
d
g
e
_
f
a
c
t
s
.
f
a
m
i
l
y
 
=
=
 
c
r
a
t
e
:
:
m
a
p
:
:
b
r
i
d
g
e
_
f
a
c
t
s
:
:
B
r
i
d
g
e
S
t
a
m
p
F
a
m
i
l
y
:
:
N
o
n
e
)
;
 
 
 
 
/
/
 
O
r
i
g
i
n
a
l
4
7
E
4
7
0
 
s
t
a
m
p
s
 
s
t
r
u
c
t
u
r
a
l
 
s
i
d
e
 
c
e
l
l
s
 
w
i
t
h
o
u
t
 
g
i
v
i
n
g
 
e
a
c
h
 
i
t
s
 
o
w
n
 
 
 
 
/
/
 
o
v
e
r
l
a
y
 
(
b
r
i
d
g
e
_
c
o
n
s
t
r
u
c
t
o
r
 
s
u
c
c
e
s
s
2
5
:
 
f
l
a
g
s
0
x
1
1
3
0
0
,
 
o
v
e
r
l
a
y
-
1
)
.
 
R
a
w
1
0
0
 
 
 
 
/
/
 
a
l
r
e
a
d
y
 
a
d
m
i
t
s
 
t
h
a
t
 
d
e
c
k
;
 
a
 
l
i
v
e
 
b
r
i
d
g
e
 
s
p
r
i
t
e
 
i
s
 
o
n
l
y
 
a
 
l
e
g
a
c
y
 
f
a
l
l
b
a
c
k
 
 
 
 
/
/
 
f
o
r
 
d
e
c
k
s
 
t
h
a
t
 
c
a
r
r
y
 
n
o
 
b
i
t
0
x
1
0
0
.
 
 
 
 
l
e
t
 
b
r
i
d
g
e
_
i
n
t
a
c
t
 
=
 
c
e
l
l
.
b
r
i
d
g
e
_
f
a
c
t
s
.
h
a
s
_
s
t
r
u
c
t
u
r
a
l
_
b
r
i
d
g
e
(
)
 
 
 
 
 
 
 
 
|
|
 
!
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
 
 
 
 
 
 
 
|
|
 
o
v
e
r
l
a
y
s
.
i
s
_
s
o
m
e
_
a
n
d
(
|
g
r
i
d
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
b
r
i
d
g
e
_
s
t
a
t
e
:
:
c
e
l
l
_
r
e
n
d
e
r
_
s
t
a
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
i
d
.
c
e
l
l
(
c
e
l
l
.
r
x
,
 
c
e
l
l
.
r
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
.
b
r
i
d
g
e
_
f
a
c
t
s
.
r
a
w
_
f
l
a
g
s
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
s
o
m
e
(
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
/
/
 
P
a
t
h
G
r
i
d
 
i
s
 
V
E
R
A
'
s
 
o
w
n
 
w
a
l
k
a
b
i
l
i
t
y
 
p
l
a
n
e
,
 
w
i
t
h
 
n
o
 
n
a
t
i
v
e
 
c
o
u
n
t
e
r
p
a
r
t
,
 
s
o
 
 
 
 
/
/
 
i
t
 
a
s
k
s
 
t
h
e
 
c
e
l
l
'
s
 
o
n
e
 
l
a
n
d
 
a
t
t
r
i
b
u
t
e
 
(
`
C
e
l
l
C
l
a
s
s
+
0
x
E
C
`
)
 
d
i
r
e
c
t
l
y
.
 
 
 
 
l
e
t
 
l
a
n
d
 
=
 
c
e
l
l
.
l
a
n
d
_
t
y
p
e
;
 
 
 
 
l
e
t
 
r
o
c
k
 
=
 
l
a
n
d
 
=
=
 
L
a
n
d
T
y
p
e
:
:
R
o
c
k
.
a
s
_
i
n
d
e
x
(
)
;
 
 
 
 
l
e
t
 
w
a
t
e
r
 
=
 
l
a
n
d
 
=
=
 
L
a
n
d
T
y
p
e
:
:
W
a
t
e
r
.
a
s
_
i
n
d
e
x
(
)
;
 
 
 
 
l
e
t
 
p
a
t
h
_
c
e
l
l
 
=
 
P
a
t
h
C
e
l
l
 
{
 
 
 
 
 
 
 
 
/
/
 
W
a
l
k
a
b
i
l
i
t
y
 
r
u
l
e
s
 
(
m
a
t
c
h
i
n
g
 
o
l
d
 
P
a
t
h
G
r
i
d
:
:
f
r
o
m
_
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
)
:
 
 
 
 
 
 
 
 
/
/
 
-
 
O
v
e
r
l
a
y
 
b
l
o
c
k
s
 
/
 
t
e
r
r
a
i
n
 
o
b
j
e
c
t
 
b
l
o
c
k
s
 
→
 
b
l
o
c
k
e
d
 
 
 
 
 
 
 
 
/
/
 
-
 
I
n
t
a
c
t
 
b
r
i
d
g
e
 
d
e
c
k
 
→
 
w
a
l
k
a
b
l
e
 
(
o
v
e
r
r
i
d
e
s
 
u
n
d
e
r
l
y
i
n
g
 
t
e
r
r
a
i
n
)
 
 
 
 
 
 
 
 
/
/
 
-
 
D
e
s
t
r
o
y
e
d
 
b
r
i
d
g
e
 
d
e
c
k
 
→
 
r
e
v
e
r
t
 
t
o
 
u
n
d
e
r
l
y
i
n
g
 
t
e
r
r
a
i
n
 
 
 
 
 
 
 
 
/
/
 
-
 
R
o
c
k
 
l
a
n
d
 
→
 
b
l
o
c
k
e
d
,
 
e
v
e
n
 
o
n
 
a
 
r
a
m
p
 
t
i
l
e
 
 
 
 
 
 
 
 
/
/
 
-
 
W
a
t
e
r
 
l
a
n
d
 
→
 
w
a
l
k
a
b
l
e
 
(
t
h
e
 
m
o
v
e
r
'
s
 
C
a
n
_
E
n
t
e
r
_
C
e
l
l
 
r
e
a
d
s
 
t
h
e
 
l
a
n
d
 
r
o
w
)
 
 
 
 
 
 
 
 
/
/
 
-
 
E
v
e
r
y
t
h
i
n
g
 
e
l
s
e
 
→
 
u
s
e
 
g
r
o
u
n
d
_
w
a
l
k
_
b
l
o
c
k
e
d
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
:
 
i
f
 
c
e
l
l
.
o
v
e
r
l
a
y
_
b
l
o
c
k
s
 
|
|
 
c
e
l
l
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
b
l
o
c
k
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
i
f
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
b
r
i
d
g
e
_
i
n
t
a
c
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
D
e
s
t
r
o
y
e
d
 
b
r
i
d
g
e
:
 
r
e
v
e
r
t
 
t
o
 
u
n
d
e
r
l
y
i
n
g
 
t
e
r
r
a
i
n
 
w
a
l
k
a
b
i
l
i
t
y
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
!
r
o
c
k
 
&
&
 
!
c
e
l
l
.
g
r
o
u
n
d
_
w
a
l
k
_
b
l
o
c
k
e
d
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
i
f
 
c
e
l
l
.
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
 
&
&
 
c
e
l
l
.
b
r
i
d
g
e
_
t
r
a
n
s
i
t
i
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
B
r
i
d
g
e
h
e
a
d
 
r
a
m
p
:
 
w
a
l
k
a
b
l
e
 
o
n
 
t
h
e
 
g
r
o
u
n
d
 
l
a
y
e
r
 
r
e
g
a
r
d
l
e
s
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
o
f
 
t
h
e
 
T
M
P
 
r
a
m
p
 
t
i
l
e
'
s
 
g
r
o
u
n
d
_
w
a
l
k
_
b
l
o
c
k
e
d
 
f
l
a
g
.
 
g
a
m
e
m
d
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
g
a
t
e
s
 
g
r
o
u
n
d
 
e
n
t
r
y
 
t
h
r
o
u
g
h
 
t
h
e
 
m
o
v
e
r
'
s
 
S
p
e
e
d
T
y
p
e
/
L
a
n
d
T
y
p
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
o
w
 
a
n
d
 
i
t
s
 
b
r
i
d
g
e
 
e
n
t
r
y
 
t
h
r
o
u
g
h
 
F
o
o
t
 
`
0
x
0
0
4
D
9
C
6
0
`
,
 
b
o
t
h
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
i
n
s
i
d
e
 
t
h
e
 
c
l
a
s
s
'
s
 
C
a
n
_
E
n
t
e
r
_
C
e
l
l
.
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
i
f
 
r
o
c
k
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
!
c
e
l
l
.
g
r
o
u
n
d
_
w
a
l
k
_
b
l
o
c
k
e
d
 
|
|
 
w
a
t
e
r
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
:
 
i
f
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
.
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
 
&
&
 
b
r
i
d
g
e
_
i
n
t
a
c
t
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
.
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
,
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
m
a
r
k
e
r
_
0
x
8
0
:
 
c
e
l
l
.
b
r
i
d
g
e
_
f
a
c
t
s
.
h
a
s
_
f
l
a
g
(
B
R
I
D
G
E
_
F
L
A
G
_
A
N
C
H
O
R
_
S
E
L
F
)
,
 
 
 
 
 
 
 
 
t
r
a
n
s
i
t
i
o
n
:
 
i
f
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
.
b
r
i
d
g
e
_
t
r
a
n
s
i
t
i
o
n
 
&
&
 
b
r
i
d
g
e
_
i
n
t
a
c
t
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
.
b
r
i
d
g
e
_
t
r
a
n
s
i
t
i
o
n
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
:
 
c
e
l
l
.
l
e
v
e
l
,
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
:
 
c
e
l
l
.
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
,
 
 
 
 
 
 
 
 
s
l
o
p
e
_
t
y
p
e
:
 
c
e
l
l
.
s
l
o
p
e
_
t
y
p
e
,
 
 
 
 
 
 
 
 
t
u
b
e
_
i
n
d
e
x
:
 
c
e
l
l
.
t
u
b
e
_
i
n
d
e
x
,
 
 
 
 
 
 
 
 
l
o
w
_
b
r
i
d
g
e
_
t
u
b
e
_
c
e
l
l
:
 
c
e
l
l
.
i
s
_
l
o
w
_
b
r
i
d
g
e
_
t
u
b
e
_
c
e
l
l
(
)
,
 
 
 
 
}
;
 
 
 
 
/
/
 
I
n
f
a
n
t
r
y
 
o
v
e
r
l
a
y
:
 
r
e
c
o
m
p
u
t
e
 
t
h
e
 
s
a
m
e
 
w
a
l
k
a
b
i
l
i
t
y
 
d
e
c
i
s
i
o
n
 
w
i
t
h
 
t
h
e
 
 
 
 
/
/
 
t
e
r
r
a
i
n
 
o
b
j
e
c
t
 
r
e
m
o
v
e
d
,
 
s
o
 
o
n
l
y
 
t
h
e
 
s
u
b
-
c
e
l
l
 
m
a
s
k
 
d
e
c
i
d
e
s
.
 
 
 
 
l
e
t
 
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
 
=
 
i
f
 
c
e
l
l
.
o
v
e
r
l
a
y
_
b
l
o
c
k
s
 
{
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
}
 
e
l
s
e
 
i
f
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
{
 
 
 
 
 
 
 
 
i
f
 
b
r
i
d
g
e
_
i
n
t
a
c
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
!
r
o
c
k
 
&
&
 
!
(
c
e
l
l
.
b
a
s
e
_
g
r
o
u
n
d
_
w
a
l
k
_
b
l
o
c
k
e
d
 
|
|
 
c
e
l
l
.
o
v
e
r
l
a
y
_
b
l
o
c
k
s
)
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
e
l
s
e
 
i
f
 
c
e
l
l
.
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
 
&
&
 
c
e
l
l
.
b
r
i
d
g
e
_
t
r
a
n
s
i
t
i
o
n
 
{
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
e
l
s
e
 
i
f
 
r
o
c
k
 
{
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
!
(
c
e
l
l
.
b
a
s
e
_
g
r
o
u
n
d
_
w
a
l
k
_
b
l
o
c
k
e
d
 
|
|
 
c
e
l
l
.
o
v
e
r
l
a
y
_
b
l
o
c
k
s
)
 
|
|
 
w
a
t
e
r
 
 
 
 
}
;
 
 
 
 
(
 
 
 
 
 
 
 
 
p
a
t
h
_
c
e
l
l
,
 
 
 
 
 
 
 
 
c
e
l
l
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
o
c
c
u
p
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
_
o
r
(
0
,
 
c
r
a
t
e
:
:
s
i
m
:
:
t
e
r
r
a
i
n
_
o
b
j
e
c
t
:
:
t
e
r
r
a
i
n
_
r
a
w
_
o
c
c
u
p
a
t
i
o
n
_
m
a
s
k
)
,
 
 
 
 
 
 
 
 
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
,
 
 
 
 
)
}
i
m
p
l
 
P
a
t
h
G
r
i
d
 
{
 
 
 
 
/
/
/
 
C
r
e
a
t
e
 
a
 
n
e
w
 
g
r
i
d
 
w
h
e
r
e
 
a
l
l
 
c
e
l
l
s
 
a
r
e
 
g
r
o
u
n
d
-
w
a
l
k
a
b
l
e
 
w
i
t
h
 
n
o
 
b
r
i
d
g
e
s
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
n
e
w
(
w
i
d
t
h
:
 
u
1
6
,
 
h
e
i
g
h
t
:
 
u
1
6
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
i
z
e
 
=
 
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
*
 
h
e
i
g
h
t
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
w
i
t
h
_
c
e
l
l
s
(
 
 
 
 
 
 
 
 
 
 
 
 
v
e
c
!
[
D
E
F
A
U
L
T
_
W
A
L
K
A
B
L
E
_
C
E
L
L
;
 
s
i
z
e
]
,
 
 
 
 
 
 
 
 
 
 
 
 
w
i
d
t
h
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
V
e
c
:
:
n
e
w
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
V
e
c
:
:
n
e
w
(
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
g
r
i
d
 
o
f
 
`
c
e
l
l
s
`
 
w
i
t
h
 
t
h
e
 
p
l
a
n
e
s
 
e
a
c
h
 
c
e
l
l
 
w
r
i
t
e
r
 
k
e
e
p
s
 
d
e
r
i
v
e
d
 
f
r
o
m
 
 
 
 
/
/
/
 
t
h
e
m
.
 
 
 
 
f
n
 
w
i
t
h
_
c
e
l
l
s
(
 
 
 
 
 
 
 
 
c
e
l
l
s
:
 
V
e
c
<
P
a
t
h
C
e
l
l
>
,
 
 
 
 
 
 
 
 
w
i
d
t
h
:
 
u
1
6
,
 
 
 
 
 
 
 
 
h
e
i
g
h
t
:
 
u
1
6
,
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
:
 
V
e
c
<
u
8
>
,
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
:
 
V
e
c
<
b
o
o
l
>
,
 
 
 
 
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
l
e
t
 
g
r
o
u
n
d
_
l
e
v
e
l
s
 
=
 
c
e
l
l
s
.
i
t
e
r
(
)
.
m
a
p
(
|
c
e
l
l
|
 
c
e
l
l
.
g
r
o
u
n
d
_
l
e
v
e
l
)
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
=
 
v
e
c
!
[
0
u
6
4
;
 
c
e
l
l
s
.
l
e
n
(
)
.
d
i
v
_
c
e
i
l
(
6
4
)
]
;
 
 
 
 
 
 
 
 
f
o
r
 
(
i
n
d
e
x
,
 
c
e
l
l
)
 
i
n
 
c
e
l
l
s
.
i
t
e
r
(
)
.
e
n
u
m
e
r
a
t
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
[
i
n
d
e
x
 
/
 
6
4
]
 
|
=
 
u
6
4
:
:
f
r
o
m
(
c
e
l
l
.
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
)
 
<
<
 
(
i
n
d
e
x
 
%
 
6
4
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
w
i
d
t
h
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
,
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
,
            revision: next_plane_revision(),
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
W
r
i
t
e
 
t
h
e
 
c
e
l
l
 
a
t
 
`
i
n
d
e
x
`
 
a
n
d
 
t
h
e
 
p
l
a
n
e
s
 
k
e
p
t
 
f
r
o
m
 
i
t
.
 
 
 
 
f
n
 
s
t
o
r
e
_
c
e
l
l
(
&
m
u
t
 
s
e
l
f
,
 
i
n
d
e
x
:
 
u
s
i
z
e
,
 
c
e
l
l
:
 
P
a
t
h
C
e
l
l
)
 
{
        if self.cells[index].ground_walkable != cell.ground_walkable {
            self.revision = next_plane_revision();
        }
 
 
 
 
 
 
 
 
s
e
l
f
.
g
r
o
u
n
d
_
l
e
v
e
l
s
[
i
n
d
e
x
]
 
=
 
c
e
l
l
.
g
r
o
u
n
d
_
l
e
v
e
l
;
 
 
 
 
 
 
 
 
l
e
t
 
b
i
t
 
=
 
1
u
6
4
 
<
<
 
(
i
n
d
e
x
 
%
 
6
4
)
;
 
 
 
 
 
 
 
 
i
f
 
c
e
l
l
.
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
[
i
n
d
e
x
 
/
 
6
4
]
 
|
=
 
b
i
t
;
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
[
i
n
d
e
x
 
/
 
6
4
]
 
&
=
 
!
b
i
t
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
[
i
n
d
e
x
]
 
=
 
c
e
l
l
;
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
A
*
 
s
e
l
e
c
t
s
 
t
h
e
 
b
r
i
d
g
e
 
c
l
o
s
e
d
 
l
i
s
t
 
f
o
r
 
t
h
e
 
c
e
l
l
 
a
t
 
`
i
n
d
e
x
`
 
 
 
 
/
/
/
 
f
r
o
m
 
`
p
a
t
h
_
h
e
i
g
h
t
`
 
(
[
`
i
s
_
a
t
_
b
r
i
d
g
e
_
l
e
v
e
l
`
]
)
,
 
f
r
o
m
 
t
h
e
 
k
e
p
t
 
p
l
a
n
e
s
:
 
 
 
 
/
/
/
 
t
h
e
 
l
e
v
e
l
 
i
s
 
r
e
a
d
 
o
n
l
y
 
f
o
r
 
a
 
s
t
r
u
c
t
u
r
a
l
 
c
e
l
l
.
 
A
 
c
e
l
l
 
p
a
s
t
 
t
h
e
 
g
r
i
d
 
 
 
 
/
/
/
 
r
e
a
d
s
 
a
s
 
t
h
e
 
d
e
f
a
u
l
t
 
b
l
o
c
k
e
d
 
c
e
l
l
 
d
o
e
s
.
 
 
 
 
f
n
 
s
e
l
e
c
t
s
_
b
r
i
d
g
e
_
l
i
s
t
_
a
t
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
i
n
d
e
x
:
 
u
s
i
z
e
,
 
 
 
 
 
 
 
 
p
a
t
h
_
h
e
i
g
h
t
:
 
i
1
6
,
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
:
 
O
p
t
i
o
n
<
&
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
>
,
 
 
 
 
 
 
 
 
c
o
o
r
d
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
t
r
u
c
t
u
r
a
l
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
.
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
i
n
d
e
x
 
/
 
6
4
)
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
s
o
m
e
_
a
n
d
(
|
w
o
r
d
|
 
w
o
r
d
 
>
>
 
(
i
n
d
e
x
 
%
 
6
4
)
 
&
 
1
 
!
=
 
0
)
;
 
 
 
 
 
 
 
 
i
f
 
s
t
r
u
c
t
u
r
a
l
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
l
e
t
 
S
o
m
e
(
d
e
c
k
)
 
=
 
t
e
r
r
a
i
n
.
a
n
d
_
t
h
e
n
(
|
t
|
 
t
.
c
o
r
r
e
c
t
e
d
_
h
i
g
h
_
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
(
c
o
o
r
d
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
p
a
t
h
_
h
e
i
g
h
t
 
=
=
 
d
e
c
k
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
s
e
l
e
c
t
e
d
 
=
 
s
t
r
u
c
t
u
r
a
l
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
e
l
e
c
t
s
_
b
r
i
d
g
e
_
l
i
s
t
(
p
a
t
h
_
h
e
i
g
h
t
,
 
(
t
r
u
e
,
 
s
e
l
f
.
g
r
o
u
n
d
_
l
e
v
e
l
s
[
i
n
d
e
x
]
 
a
s
 
i
8
 
a
s
 
i
1
6
)
)
;
 
 
 
 
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
e
c
t
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
i
n
d
e
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
s
o
m
e
_
a
n
d
(
|
c
e
l
l
|
 
i
s
_
a
t
_
b
r
i
d
g
e
_
l
e
v
e
l
(
p
a
t
h
_
h
e
i
g
h
t
,
 
c
e
l
l
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
t
h
e
 
k
e
p
t
 
p
l
a
n
e
s
 
m
a
t
c
h
 
t
h
e
 
c
e
l
l
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
s
e
l
e
c
t
e
d
 
 
 
 
}
 
 
 
 
/
/
/
 
T
e
r
r
a
i
n
-
o
b
j
e
c
t
 
s
u
b
-
c
e
l
l
 
o
c
c
u
p
a
t
i
o
n
 
b
i
t
s
 
a
t
 
a
 
c
e
l
l
,
 
i
n
 
c
e
l
l
-
p
l
a
n
e
 
f
o
r
m
 
 
 
 
/
/
/
 
(
`
0
x
0
4
|
0
x
0
8
|
0
x
1
0
`
)
.
 
Z
e
r
o
 
w
h
e
n
 
t
h
e
 
c
e
l
l
 
h
o
l
d
s
 
n
o
 
t
e
r
r
a
i
n
 
o
b
j
e
c
t
 
o
r
 
t
h
e
 
 
 
 
/
/
/
 
g
r
i
d
 
c
a
r
r
i
e
s
 
n
o
 
t
e
r
r
a
i
n
-
o
b
j
e
c
t
 
o
v
e
r
l
a
y
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
_
a
t
(
&
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
-
>
 
u
8
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
|
|
 
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
0
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
i
d
x
 
=
 
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
s
e
l
f
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
.
g
e
t
(
i
d
x
)
.
c
o
p
i
e
d
(
)
.
u
n
w
r
a
p
_
o
r
(
0
)
 
 
 
 
}
 
 
 
 
/
/
/
 
G
r
o
u
n
d
 
w
a
l
k
a
b
i
l
i
t
y
 
f
o
r
 
a
n
 
i
n
f
a
n
t
r
y
 
m
o
v
e
r
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
I
d
e
n
t
i
c
a
l
 
t
o
 
`
i
s
_
w
a
l
k
a
b
l
e
`
 
e
x
c
e
p
t
 
f
o
r
 
t
h
e
 
t
e
r
r
a
i
n
-
o
b
j
e
c
t
 
c
l
a
u
s
e
:
 
r
e
t
a
i
l
 
 
 
 
/
/
/
 
t
e
r
r
a
i
n
 
o
b
j
e
c
t
s
 
o
c
c
u
p
y
 
s
u
b
-
c
e
l
l
s
,
 
s
o
 
a
 
t
r
e
e
 
o
r
 
r
o
c
k
 
o
n
l
y
 
c
l
o
s
e
s
 
t
h
e
 
c
e
l
l
 
 
 
 
/
/
/
 
t
o
 
i
n
f
a
n
t
r
y
 
w
h
e
n
 
i
t
s
 
m
a
s
k
 
f
i
l
l
s
 
e
v
e
r
y
 
f
u
n
c
t
i
o
n
a
l
 
s
u
b
-
c
e
l
l
.
 
A
n
y
 
o
t
h
e
r
 
 
 
 
/
/
/
 
b
l
o
c
k
i
n
g
 
c
l
a
u
s
e
 
(
c
l
i
f
f
,
 
o
v
e
r
l
a
y
,
 
`
g
r
o
u
n
d
_
w
a
l
k
_
b
l
o
c
k
e
d
`
,
 
d
e
s
t
r
o
y
e
d
 
b
r
i
d
g
e
)
 
 
 
 
/
/
/
 
s
t
i
l
l
 
b
l
o
c
k
s
.
 
 
 
 
#
[
c
f
g
(
t
e
s
t
)
]
 
 
 
 
p
u
b
 
f
n
 
i
s
_
w
a
l
k
a
b
l
e
_
f
o
r
_
i
n
f
a
n
t
r
y
(
&
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
|
|
 
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
i
d
x
 
=
 
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
l
e
t
 
b
i
t
s
 
=
 
s
e
l
f
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
.
g
e
t
(
i
d
x
)
.
c
o
p
i
e
d
(
)
.
u
n
w
r
a
p
_
o
r
(
0
)
;
 
 
 
 
 
 
 
 
i
f
 
b
i
t
s
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
s
e
l
f
.
c
e
l
l
s
[
i
d
x
]
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
b
l
o
c
k
s
_
i
n
f
a
n
t
r
y
(
b
i
t
s
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
i
d
x
)
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
p
i
e
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
_
o
r
(
s
e
l
f
.
c
e
l
l
s
[
i
d
x
]
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
)
 
 
 
 
}
 
 
 
 
/
/
/
 
G
r
i
d
 
w
i
d
t
h
 
a
c
c
e
s
s
o
r
.
 
 
 
 
p
u
b
 
f
n
 
w
i
d
t
h
(
&
s
e
l
f
)
 
-
>
 
u
1
6
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
i
d
t
h
 
 
 
 
}
 
 
 
 
/
/
/
 
G
r
i
d
 
h
e
i
g
h
t
 
a
c
c
e
s
s
o
r
.
 
 
 
 
p
u
b
 
f
n
 
h
e
i
g
h
t
(
&
s
e
l
f
)
 
-
>
 
u
1
6
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
h
e
i
g
h
t
 
 
 
 
}
 
 
 
 
/
/
/
 
E
v
e
r
y
 
c
e
l
l
'
s
 
g
r
o
u
n
d
 
l
e
v
e
l
 
i
n
 
c
e
l
l
 
o
r
d
e
r
 
(
`
y
 
*
 
w
i
d
t
h
 
+
 
x
`
)
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
A
 
d
e
r
i
v
e
d
 
v
a
l
u
e
,
 
n
o
t
 
p
e
r
s
i
s
t
e
d
 
s
i
m
u
l
a
t
i
o
n
 
s
t
a
t
e
:
 
 
 
 
/
/
/
 
`
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
`
 
i
s
 
t
h
e
 
t
e
r
r
a
i
n
-
l
e
v
e
l
 
o
w
n
e
r
 
a
n
d
 
`
P
a
t
h
G
r
i
d
`
 
i
s
 
t
h
e
 
 
 
 
/
/
/
 
c
u
r
r
e
n
t
 
p
a
t
h
/
c
a
c
h
e
 
p
r
o
j
e
c
t
i
o
n
.
 
 
 
 
p
u
b
 
f
n
 
g
r
o
u
n
d
_
h
e
i
g
h
t
_
g
r
i
d
(
&
s
e
l
f
)
 
-
>
 
&
[
u
8
]
 
{
 
 
 
 
 
 
 
 
d
e
b
u
g
_
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
c
e
l
l
|
 
c
e
l
l
.
g
r
o
u
n
d
_
l
e
v
e
l
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
q
(
s
e
l
f
.
g
r
o
u
n
d
_
l
e
v
e
l
s
.
i
t
e
r
(
)
.
c
o
p
i
e
d
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
t
h
e
 
l
e
v
e
l
 
t
a
b
l
e
 
m
a
t
c
h
e
s
 
t
h
e
 
c
e
l
l
s
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
&
s
e
l
f
.
g
r
o
u
n
d
_
l
e
v
e
l
s
 
 
 
 
}
 
 
 
 
/
/
/
 
M
a
r
k
 
a
 
c
e
l
l
 
a
s
 
b
l
o
c
k
e
d
 
(
g
r
o
u
n
d
 
l
a
y
e
r
)
 
o
r
 
u
n
b
l
o
c
k
e
d
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
s
e
t
_
b
l
o
c
k
e
d
(
&
m
u
t
 
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
,
 
b
l
o
c
k
e
d
:
 
b
o
o
l
)
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
<
 
s
e
l
f
.
w
i
d
t
h
 
&
&
 
y
 
<
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
d
x
 
=
 
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
;
            if self.cells[idx].ground_walkable == blocked {
                self.revision = next_plane_revision();
            }
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
[
i
d
x
]
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
 
=
 
!
b
l
o
c
k
e
d
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
C
h
e
c
k
 
i
f
 
a
 
c
e
l
l
 
i
s
 
g
r
o
u
n
d
-
w
a
l
k
a
b
l
e
.
 
O
u
t
-
o
f
-
b
o
u
n
d
s
 
=
 
i
m
p
a
s
s
a
b
l
e
.
 
 
 
 
p
u
b
 
f
n
 
i
s
_
w
a
l
k
a
b
l
e
(
&
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
|
|
 
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
i
d
x
 
=
 
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
[
i
d
x
]
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
    }

    /// The state of the ground walkability plane, as a number that changes
    /// when and only when the plane changes.
    ///
    /// A derived cache over the plane ([`crate::sim::pathfinding::GoalField`])
    /// names the state it read, so it can tell a plane that still holds from
    /// one that moved.
    pub fn revision(&self) -> u64 {
        self.revision
 
 
 
 
}
 
 
 
 
/
/
/
 
C
h
e
c
k
 
i
f
 
a
 
c
e
l
l
 
i
s
 
w
a
l
k
a
b
l
e
 
o
n
 
a
 
s
p
e
c
i
f
i
c
 
m
o
v
e
m
e
n
t
 
l
a
y
e
r
.
 
 
 
 
p
u
b
 
f
n
 
i
s
_
w
a
l
k
a
b
l
e
_
o
n
_
l
a
y
e
r
(
&
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
,
 
l
a
y
e
r
:
 
M
o
v
e
m
e
n
t
L
a
y
e
r
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
c
e
l
l
)
 
=
 
s
e
l
f
.
c
e
l
l
(
x
,
 
y
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
m
a
t
c
h
 
l
a
y
e
r
 
{
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
G
r
o
u
n
d
 
=
>
 
c
e
l
l
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
B
r
i
d
g
e
 
=
>
 
c
e
l
l
.
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
A
i
r
 
|
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
U
n
d
e
r
g
r
o
u
n
d
 
=
>
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
C
h
e
c
k
 
i
f
 
a
 
c
e
l
l
 
i
s
 
w
a
l
k
a
b
l
e
 
o
n
 
e
i
t
h
e
r
 
g
r
o
u
n
d
 
o
r
 
b
r
i
d
g
e
 
l
a
y
e
r
.
 
 
 
 
p
u
b
 
f
n
 
i
s
_
a
n
y
_
l
a
y
e
r
_
w
a
l
k
a
b
l
e
(
&
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
i
s
_
w
a
l
k
a
b
l
e
(
x
,
 
y
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
t
r
u
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
i
s
_
w
a
l
k
a
b
l
e
_
o
n
_
l
a
y
e
r
(
x
,
 
y
,
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
B
r
i
d
g
e
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
c
c
e
s
s
 
f
u
l
l
 
c
e
l
l
 
d
a
t
a
.
 
R
e
t
u
r
n
s
 
`
N
o
n
e
`
 
f
o
r
 
o
u
t
-
o
f
-
b
o
u
n
d
s
.
 
 
 
 
p
u
b
 
f
n
 
c
e
l
l
(
&
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
-
>
 
O
p
t
i
o
n
<
&
P
a
t
h
C
e
l
l
>
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
|
|
 
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
)
 
 
 
 
}
 
 
 
 
p
u
b
 
f
n
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
(
&
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
-
>
 
O
p
t
i
o
n
<
u
8
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
(
x
,
 
y
)
.
a
n
d
_
t
h
e
n
(
P
a
t
h
C
e
l
l
:
:
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
_
i
f
_
a
n
y
)
 
 
 
 
}
 
 
 
 
/
/
/
 
B
u
i
l
d
 
f
r
o
m
 
r
e
s
o
l
v
e
d
 
t
e
r
r
a
i
n
 
w
i
t
h
o
u
t
 
a
 
l
i
v
e
 
o
v
e
r
l
a
y
 
s
u
r
f
a
c
e
:
 
a
 
b
r
i
d
g
e
 
 
 
 
/
/
/
 
d
e
c
k
 
w
i
t
h
o
u
t
 
b
i
t
0
x
1
0
0
 
p
r
o
j
e
c
t
s
 
a
s
 
c
o
l
l
a
p
s
e
d
.
 
 
 
 
p
u
b
 
f
n
 
f
r
o
m
_
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
(
t
e
r
r
a
i
n
:
 
&
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
f
r
o
m
_
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
_
w
i
t
h
_
b
r
i
d
g
e
s
(
t
e
r
r
a
i
n
,
 
N
o
n
e
)
 
 
 
 
}
 
 
 
 
/
/
/
 
B
u
i
l
d
 
f
r
o
m
 
r
e
s
o
l
v
e
d
 
t
e
r
r
a
i
n
 
w
i
t
h
 
b
r
i
d
g
e
 
m
e
t
a
d
a
t
a
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
G
r
o
u
n
d
 
w
a
l
k
a
b
i
l
i
t
y
:
 
w
a
t
e
r
 
c
e
l
l
s
 
a
n
d
 
b
r
i
d
g
e
 
d
e
c
k
 
c
e
l
l
s
 
a
r
e
 
k
e
p
t
 
w
a
l
k
a
b
l
e
 
 
 
 
/
/
/
 
e
v
e
n
 
w
h
e
n
 
`
g
r
o
u
n
d
_
w
a
l
k
_
b
l
o
c
k
e
d
`
 
i
s
 
t
r
u
e
;
 
S
p
e
e
d
T
y
p
e
-
d
e
p
e
n
d
e
n
t
 
b
l
o
c
k
i
n
g
 
 
 
 
/
/
/
 
b
e
l
o
n
g
s
 
t
o
 
t
h
e
 
r
e
a
d
e
r
s
'
 
l
a
n
d
 
r
o
w
s
 
(
a
 
s
e
a
r
c
h
'
s
 
F
o
o
t
 
`
+
0
x
1
A
C
`
 
r
e
a
d
s
 
i
t
s
 
 
 
 
/
/
/
 
o
w
n
)
.
 
 
 
 
p
u
b
 
f
n
 
f
r
o
m
_
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
_
w
i
t
h
_
b
r
i
d
g
e
s
(
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
:
 
&
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
,
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
s
:
 
O
p
t
i
o
n
<
&
O
v
e
r
l
a
y
G
r
i
d
>
,
 
 
 
 
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
i
z
e
 
=
 
t
e
r
r
a
i
n
.
w
i
d
t
h
(
)
 
a
s
 
u
s
i
z
e
 
*
 
t
e
r
r
a
i
n
.
h
e
i
g
h
t
(
)
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
e
l
l
s
 
=
 
v
e
c
!
[
D
E
F
A
U
L
T
_
B
L
O
C
K
E
D
_
C
E
L
L
;
 
s
i
z
e
]
;
 
 
 
 
 
 
 
 
/
/
 
R
e
t
a
i
l
 
t
e
r
r
a
i
n
 
o
c
c
u
p
a
t
i
o
n
 
i
s
 
a
 
p
e
r
-
c
e
l
l
 
*
s
u
b
-
c
e
l
l
*
 
m
a
s
k
 
t
h
a
t
 
o
n
l
y
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
i
n
f
a
n
t
r
y
 
e
n
t
r
y
 
g
a
t
e
 
r
e
a
d
s
;
 
v
e
h
i
c
l
e
s
 
k
e
e
p
 
t
h
e
 
w
h
o
l
e
-
c
e
l
l
 
b
l
o
c
k
.
 
T
h
e
s
e
 
 
 
 
 
 
 
 
/
/
 
t
w
o
 
s
i
d
e
 
t
a
b
l
e
s
 
c
a
r
r
y
 
t
h
e
 
i
n
f
a
n
t
r
y
 
v
i
e
w
 
w
i
t
h
o
u
t
 
c
h
a
n
g
i
n
g
 
 
 
 
 
 
 
 
/
/
 
`
P
a
t
h
C
e
l
l
:
:
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
`
,
 
w
h
i
c
h
 
e
v
e
r
y
 
n
o
n
-
i
n
f
a
n
t
r
y
 
c
o
n
s
u
m
e
r
 
r
e
a
d
s
.
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
 
=
 
v
e
c
!
[
0
u
8
;
 
s
i
z
e
]
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
 
=
 
v
e
c
!
[
f
a
l
s
e
;
 
s
i
z
e
]
;
 
 
 
 
 
 
 
 
f
o
r
 
c
e
l
l
 
i
n
 
t
e
r
r
a
i
n
.
i
t
e
r
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
p
a
t
h
_
c
e
l
l
,
 
b
i
t
s
,
 
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
)
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
_
t
e
r
r
a
i
n
_
p
a
t
h
_
c
e
l
l
(
c
e
l
l
,
 
o
v
e
r
l
a
y
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
n
d
e
x
 
=
 
c
e
l
l
.
r
y
 
a
s
 
u
s
i
z
e
 
*
 
t
e
r
r
a
i
n
.
w
i
d
t
h
(
)
 
a
s
 
u
s
i
z
e
 
+
 
c
e
l
l
.
r
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
s
l
o
t
)
 
=
 
c
e
l
l
s
.
g
e
t
_
m
u
t
(
i
n
d
e
x
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
*
s
l
o
t
 
=
 
p
a
t
h
_
c
e
l
l
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
s
l
o
t
)
 
=
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
.
g
e
t
_
m
u
t
(
i
n
d
e
x
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
*
s
l
o
t
 
=
 
b
i
t
s
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
s
l
o
t
)
 
=
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
.
g
e
t
_
m
u
t
(
i
n
d
e
x
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
*
s
l
o
t
 
=
 
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
e
l
f
:
:
w
i
t
h
_
c
e
l
l
s
(
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
.
w
i
d
t
h
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
.
h
e
i
g
h
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
 
 
 
/
/
/
 
P
u
b
l
i
s
h
 
j
u
s
t
 
o
n
e
 
r
e
c
a
l
c
u
l
a
t
e
d
 
t
e
r
r
a
i
n
 
c
e
l
l
.
 
E
x
i
s
t
i
n
g
 
s
t
r
u
c
t
u
r
e
 
p
r
e
s
e
n
c
e
 
 
 
 
/
/
/
 
i
s
 
s
u
p
p
l
i
e
d
 
b
y
 
t
h
e
 
w
o
r
l
d
 
o
w
n
e
r
;
 
u
n
r
e
l
a
t
e
d
 
c
e
l
l
s
 
a
n
d
 
z
o
n
e
 
g
r
a
p
h
s
 
s
t
a
y
 
i
n
t
a
c
t
.
 
 
 
 
/
/
/
 
T
a
b
l
e
l
e
s
s
 
h
e
a
d
l
e
s
s
 
g
r
i
d
s
 
r
e
t
a
i
n
 
t
h
e
i
r
 
d
o
c
u
m
e
n
t
e
d
 
P
a
t
h
C
e
l
l
-
o
n
l
y
 
f
a
l
l
b
a
c
k
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
r
e
f
r
e
s
h
_
r
e
s
o
l
v
e
d
_
c
e
l
l
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
c
e
l
l
:
 
&
c
r
a
t
e
:
:
m
a
p
:
:
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
:
:
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
C
e
l
l
,
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
s
:
 
O
p
t
i
o
n
<
&
O
v
e
r
l
a
y
G
r
i
d
>
,
 
 
 
 
 
 
 
 
s
t
r
u
c
t
u
r
e
_
b
l
o
c
k
e
d
:
 
b
o
o
l
,
 
 
 
 
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
c
e
l
l
.
r
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
|
|
 
c
e
l
l
.
r
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
i
n
d
e
x
 
=
 
u
s
i
z
e
:
:
f
r
o
m
(
c
e
l
l
.
r
y
)
 
*
 
u
s
i
z
e
:
:
f
r
o
m
(
s
e
l
f
.
w
i
d
t
h
)
 
+
 
u
s
i
z
e
:
:
f
r
o
m
(
c
e
l
l
.
r
x
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
p
a
t
h
_
c
e
l
l
,
 
b
i
t
s
,
 
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
)
 
=
 
p
r
o
j
e
c
t
_
t
e
r
r
a
i
n
_
p
a
t
h
_
c
e
l
l
(
c
e
l
l
,
 
o
v
e
r
l
a
y
s
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
s
t
o
r
e
_
c
e
l
l
(
i
n
d
e
x
,
 
p
a
t
h
_
c
e
l
l
)
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
s
l
o
t
)
 
=
 
s
e
l
f
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
.
g
e
t
_
m
u
t
(
i
n
d
e
x
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
*
s
l
o
t
 
=
 
b
i
t
s
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
s
l
o
t
)
 
=
 
s
e
l
f
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
.
g
e
t
_
m
u
t
(
i
n
d
e
x
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
*
s
l
o
t
 
=
 
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
s
t
r
u
c
t
u
r
e
_
b
l
o
c
k
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
b
l
o
c
k
_
s
t
r
u
c
t
u
r
e
_
c
e
l
l
(
c
e
l
l
.
r
x
,
 
c
e
l
l
.
r
y
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
a
d
-
o
n
l
y
 
c
o
u
n
t
e
r
p
a
r
t
 
o
f
 
t
h
e
 
o
n
e
-
c
e
l
l
 
p
u
b
l
i
s
h
e
r
.
 
O
r
d
i
n
a
r
y
 
E
n
t
e
r
/
E
x
i
t
 
 
 
 
/
/
/
 
u
s
u
a
l
l
y
 
r
e
c
o
m
p
u
t
e
s
 
u
n
c
h
a
n
g
e
d
 
t
e
r
r
a
i
n
;
 
r
e
t
a
i
n
 
t
h
e
 
s
h
a
r
e
d
 
g
r
i
d
 
A
r
c
 
t
h
e
n
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
r
e
s
o
l
v
e
d
_
c
e
l
l
_
i
s
_
c
u
r
r
e
n
t
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
c
e
l
l
:
 
&
c
r
a
t
e
:
:
m
a
p
:
:
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
:
:
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
C
e
l
l
,
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
s
:
 
O
p
t
i
o
n
<
&
O
v
e
r
l
a
y
G
r
i
d
>
,
 
 
 
 
 
 
 
 
s
t
r
u
c
t
u
r
e
_
b
l
o
c
k
e
d
:
 
b
o
o
l
,
 
 
 
 
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
c
e
l
l
.
r
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
|
|
 
c
e
l
l
.
r
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
i
n
d
e
x
 
=
 
u
s
i
z
e
:
:
f
r
o
m
(
c
e
l
l
.
r
y
)
 
*
 
u
s
i
z
e
:
:
f
r
o
m
(
s
e
l
f
.
w
i
d
t
h
)
 
+
 
u
s
i
z
e
:
:
f
r
o
m
(
c
e
l
l
.
r
x
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
p
r
o
j
e
c
t
e
d
,
 
b
i
t
s
,
 
m
u
t
 
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
)
 
=
 
p
r
o
j
e
c
t
_
t
e
r
r
a
i
n
_
p
a
t
h
_
c
e
l
l
(
c
e
l
l
,
 
o
v
e
r
l
a
y
s
)
;
 
 
 
 
 
 
 
 
i
f
 
s
t
r
u
c
t
u
r
e
_
b
l
o
c
k
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
e
d
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
 
=
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
 
 
 
 
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
 
=
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
[
i
n
d
e
x
]
 
=
=
 
p
r
o
j
e
c
t
e
d
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
i
n
d
e
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
n
o
n
e
_
o
r
(
|
o
l
d
|
 
*
o
l
d
 
=
=
 
b
i
t
s
)
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
i
n
d
e
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
n
o
n
e
_
o
r
(
|
o
l
d
|
 
*
o
l
d
 
=
=
 
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
m
a
r
k
e
d
 
s
t
r
u
c
t
u
r
e
 
c
l
o
s
e
s
 
g
r
o
u
n
d
 
m
o
v
e
m
e
n
t
 
e
v
e
n
 
w
h
e
r
e
 
t
e
r
r
a
i
n
 
o
c
c
u
p
a
t
i
o
n
 
 
 
 
/
/
/
 
l
e
a
v
e
s
 
a
n
 
i
n
f
a
n
t
r
y
 
s
u
b
-
c
e
l
l
 
f
r
e
e
.
 
D
e
c
k
 
m
o
v
e
m
e
n
t
 
a
b
o
v
e
 
i
t
 
i
s
 
i
n
d
e
p
e
n
d
e
n
t
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
b
l
o
c
k
_
s
t
r
u
c
t
u
r
e
_
c
e
l
l
(
&
m
u
t
 
s
e
l
f
,
 
x
:
 
u
1
6
,
 
y
:
 
u
1
6
)
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
>
=
 
s
e
l
f
.
w
i
d
t
h
 
|
|
 
y
 
>
=
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
i
n
d
e
x
 
=
 
u
s
i
z
e
:
:
f
r
o
m
(
y
)
 
*
 
u
s
i
z
e
:
:
f
r
o
m
(
s
e
l
f
.
w
i
d
t
h
)
 
+
 
u
s
i
z
e
:
:
f
r
o
m
(
x
)
;
        if self.cells[index].ground_walkable {
            self.revision = next_plane_revision();
        }
 
 
 
 
 
 
 
 
s
e
l
f
.
c
e
l
l
s
[
i
n
d
e
x
]
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
 
=
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
s
l
o
t
)
 
=
 
s
e
l
f
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
.
g
e
t
_
m
u
t
(
i
n
d
e
x
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
*
s
l
o
t
 
=
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
C
o
m
p
u
t
e
 
c
e
l
l
s
 
w
h
o
s
e
 
p
a
t
h
-
r
e
l
e
v
a
n
t
 
w
a
l
k
a
b
i
l
i
t
y
 
d
i
f
f
e
r
s
 
b
e
t
w
e
e
n
 
t
w
o
 
g
r
i
d
s
.
 
 
 
 
/
/
/
 
R
e
t
u
r
n
s
 
`
N
o
n
e
`
 
i
f
 
g
r
i
d
s
 
h
a
v
e
 
d
i
f
f
e
r
e
n
t
 
d
i
m
e
n
s
i
o
n
s
 
(
f
u
l
l
 
r
e
b
u
i
l
d
 
n
e
e
d
e
d
)
.
 
 
 
 
p
u
b
 
f
n
 
d
i
f
f
_
c
e
l
l
s
(
&
s
e
l
f
,
 
o
t
h
e
r
:
 
&
P
a
t
h
G
r
i
d
)
 
-
>
 
O
p
t
i
o
n
<
V
e
c
<
(
u
1
6
,
 
u
1
6
)
>
>
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
w
i
d
t
h
 
!
=
 
o
t
h
e
r
.
w
i
d
t
h
 
|
|
 
s
e
l
f
.
h
e
i
g
h
t
 
!
=
 
o
t
h
e
r
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
w
 
=
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
h
a
n
g
e
d
 
=
 
V
e
c
:
:
n
e
w
(
)
;
 
 
 
 
 
 
 
 
f
o
r
 
(
i
d
x
,
 
(
a
,
 
b
)
)
 
i
n
 
s
e
l
f
.
c
e
l
l
s
.
i
t
e
r
(
)
.
z
i
p
(
o
t
h
e
r
.
c
e
l
l
s
.
i
t
e
r
(
)
)
.
e
n
u
m
e
r
a
t
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
a
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
 
!
=
 
b
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
a
.
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
 
!
=
 
b
.
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
a
.
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
!
=
 
b
.
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
a
.
b
r
i
d
g
e
_
m
a
r
k
e
r
_
0
x
8
0
 
!
=
 
b
.
b
r
i
d
g
e
_
m
a
r
k
e
r
_
0
x
8
0
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
a
.
t
r
a
n
s
i
t
i
o
n
 
!
=
 
b
.
t
r
a
n
s
i
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
a
.
g
r
o
u
n
d
_
l
e
v
e
l
 
!
=
 
b
.
g
r
o
u
n
d
_
l
e
v
e
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
a
.
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
 
!
=
 
b
.
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
a
.
s
l
o
p
e
_
t
y
p
e
 
!
=
 
b
.
s
l
o
p
e
_
t
y
p
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
a
.
t
u
b
e
_
i
n
d
e
x
 
!
=
 
b
.
t
u
b
e
_
i
n
d
e
x
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
a
.
l
o
w
_
b
r
i
d
g
e
_
t
u
b
e
_
c
e
l
l
 
!
=
 
b
.
l
o
w
_
b
r
i
d
g
e
_
t
u
b
e
_
c
e
l
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
e
l
f
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
.
g
e
t
(
i
d
x
)
 
!
=
 
o
t
h
e
r
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
c
e
l
l
_
b
i
t
s
.
g
e
t
(
i
d
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
e
l
f
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
.
g
e
t
(
i
d
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
!
=
 
o
t
h
e
r
.
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
_
w
i
t
h
o
u
t
_
t
e
r
r
a
i
n
_
o
b
j
e
c
t
.
g
e
t
(
i
d
x
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
h
a
n
g
e
d
.
p
u
s
h
(
(
(
i
d
x
 
%
 
w
)
 
a
s
 
u
1
6
,
 
(
i
d
x
 
/
 
w
)
 
a
s
 
u
1
6
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
o
m
e
(
c
h
a
n
g
e
d
)
 
 
 
 
}
 
 
 
 
/
/
/
 
M
a
r
k
 
c
e
l
l
s
 
o
c
c
u
p
i
e
d
 
b
y
 
a
 
b
u
i
l
d
i
n
g
 
f
o
o
t
p
r
i
n
t
 
a
s
 
b
l
o
c
k
e
d
 
(
g
r
o
u
n
d
 
l
a
y
e
r
)
.
 
 
 
 
/
/
/
 
B
u
i
l
d
i
n
g
s
 
o
n
l
y
 
b
l
o
c
k
 
t
h
e
 
g
r
o
u
n
d
 
l
a
y
e
r
 
—
 
b
r
i
d
g
e
 
d
e
c
k
s
 
a
b
o
v
e
 
a
r
e
 
u
n
a
f
f
e
c
t
e
d
.
 
 
 
 
/
/
/
 
A
d
d
O
c
c
u
p
y
/
R
e
m
o
v
e
O
c
c
u
p
y
 
a
r
t
.
i
n
i
 
o
v
e
r
r
i
d
e
s
 
a
r
e
 
i
n
t
e
n
t
i
o
n
a
l
l
y
 
i
g
n
o
r
e
d
 
h
e
r
e
:
 
 
 
 
/
/
/
 
t
h
e
y
 
a
f
f
e
c
t
 
h
i
d
d
e
n
 
o
c
c
u
p
a
n
c
y
 
c
o
u
n
t
e
r
s
,
 
n
o
t
 
t
h
e
 
r
e
a
l
 
f
o
u
n
d
a
t
i
o
n
.
 
W
h
e
n
 
 
 
 
/
/
/
 
`
h
a
s
_
b
i
b
`
 
i
s
 
t
r
u
e
,
 
t
h
e
 
e
a
s
t
-
e
d
g
e
 
c
o
l
u
m
n
 
o
f
 
t
h
e
 
f
o
u
n
d
a
t
i
o
n
 
i
s
 
l
e
f
t
 
u
n
b
l
o
c
k
e
d
 
s
o
 
u
n
i
t
s
 
 
 
 
/
/
/
 
c
a
n
 
d
r
i
v
e
 
a
c
r
o
s
s
 
t
h
e
 
b
i
b
 
s
t
r
i
p
 
—
 
m
a
t
c
h
e
s
 
t
h
e
 
o
r
i
g
i
n
a
l
 
e
n
g
i
n
e
'
s
 
H
a
s
B
i
b
 
 
 
 
/
/
/
 
r
e
l
a
x
a
t
i
o
n
 
i
n
 
t
h
e
 
p
e
r
-
c
e
l
l
 
o
c
c
u
p
a
n
t
 
c
h
a
i
n
 
c
h
e
c
k
 
(
p
r
o
b
e
s
 
e
a
s
t
 
n
e
i
g
h
b
o
r
;
 
 
 
 
/
/
/
 
s
k
i
p
s
 
b
l
o
c
k
i
n
g
 
w
h
e
n
 
t
h
a
t
 
n
e
i
g
h
b
o
r
 
i
s
n
'
t
 
t
h
e
 
s
a
m
e
 
b
u
i
l
d
i
n
g
)
.
 
 
 
 
/
/
/
 
N
u
m
b
e
r
I
m
p
a
s
s
a
b
l
e
R
o
w
s
 
i
s
 
l
i
v
e
 
`
C
a
n
_
E
n
t
e
r
_
C
e
l
l
`
 
s
t
a
t
e
,
 
n
o
t
 
s
t
a
t
i
c
 
g
r
i
d
 
d
a
t
a
.
 
 
 
 
p
u
b
 
f
n
 
b
l
o
c
k
_
b
u
i
l
d
i
n
g
_
m
o
v
e
m
e
n
t
_
c
e
l
l
s
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
c
e
l
l
_
r
x
:
 
u
1
6
,
 
 
 
 
 
 
 
 
c
e
l
l
_
r
y
:
 
u
1
6
,
 
 
 
 
 
 
 
 
f
o
u
n
d
a
t
i
o
n
:
 
&
c
r
a
t
e
:
:
r
u
l
e
s
:
:
f
o
u
n
d
a
t
i
o
n
:
:
F
o
u
n
d
a
t
i
o
n
,
 
 
 
 
 
 
 
 
h
a
s
_
b
i
b
:
 
b
o
o
l
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
b
l
o
c
k
i
n
g
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
p
r
o
d
u
c
t
i
o
n
:
:
b
u
i
l
d
i
n
g
_
m
o
v
e
m
e
n
t
_
b
l
o
c
k
i
n
g
_
c
e
l
l
s
(
 
 
 
 
 
 
 
 
 
 
 
 
(
c
e
l
l
_
r
x
,
 
c
e
l
l
_
r
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
o
u
n
d
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
b
i
b
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
f
o
r
 
(
r
x
,
 
r
y
)
 
i
n
 
b
l
o
c
k
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
b
l
o
c
k
_
s
t
r
u
c
t
u
r
e
_
c
e
l
l
(
r
x
,
 
r
y
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
C
o
n
s
t
r
u
c
t
 
f
r
o
m
 
r
a
w
 
c
e
l
l
 
d
a
t
a
 
(
t
e
s
t
 
h
e
l
p
e
r
)
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
f
r
o
m
_
c
e
l
l
s
(
c
e
l
l
s
:
 
V
e
c
<
P
a
t
h
C
e
l
l
>
,
 
w
i
d
t
h
:
 
u
1
6
,
 
h
e
i
g
h
t
:
 
u
1
6
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
w
i
t
h
_
c
e
l
l
s
(
c
e
l
l
s
,
 
w
i
d
t
h
,
 
h
e
i
g
h
t
,
 
V
e
c
:
:
n
e
w
(
)
,
 
V
e
c
:
:
n
e
w
(
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
e
s
t
-
o
n
l
y
 
h
e
l
p
e
r
:
 
d
i
r
e
c
t
l
y
 
w
r
i
t
e
 
a
 
c
e
l
l
'
s
 
b
r
i
d
g
e
 
f
i
e
l
d
s
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
s
e
t
_
c
e
l
l
_
f
o
r
_
t
e
s
t
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
x
:
 
u
1
6
,
 
 
 
 
 
 
 
 
y
:
 
u
1
6
,
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
:
 
u
8
,
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
:
 
b
o
o
l
,
 
 
 
 
 
 
 
 
t
r
a
n
s
i
t
i
o
n
:
 
b
o
o
l
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
<
 
s
e
l
f
.
w
i
d
t
h
 
&
&
 
y
 
<
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
d
x
 
=
 
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
 
=
 
i
f
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
.
s
a
t
u
r
a
t
i
n
g
_
a
d
d
(
4
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
0
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
s
t
o
r
e
_
c
e
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
P
a
t
h
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
:
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
m
a
r
k
e
r
_
0
x
8
0
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
a
n
s
i
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
l
o
p
e
_
t
y
p
e
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
u
b
e
_
i
n
d
e
x
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
w
_
b
r
i
d
g
e
_
t
u
b
e
_
c
e
l
l
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
S
e
t
 
a
 
b
r
i
d
g
e
 
c
e
l
l
 
w
i
t
h
 
`
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
`
,
 
`
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
`
 
a
n
d
 
 
 
 
/
/
/
 
`
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
`
 
c
h
o
s
e
n
 
i
n
d
e
p
e
n
d
e
n
t
l
y
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
`
s
e
t
_
c
e
l
l
_
f
o
r
_
t
e
s
t
`
 
d
e
r
i
v
e
s
 
`
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
`
 
f
r
o
m
 
`
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
`
 
a
n
d
 
 
 
 
/
/
/
 
`
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
`
 
f
r
o
m
 
`
g
r
o
u
n
d
_
l
e
v
e
l
`
,
 
s
o
 
i
t
 
c
a
n
n
o
t
 
e
x
p
r
e
s
s
 
a
 
c
e
l
l
 
t
h
a
t
 
 
 
 
/
/
/
 
i
s
 
s
t
r
u
c
t
u
r
a
l
l
y
 
p
a
r
t
 
o
f
 
a
 
s
p
a
n
 
w
h
i
l
e
 
i
t
s
 
w
a
l
k
a
b
i
l
i
t
y
 
p
e
r
m
i
s
s
i
o
n
 
o
r
 
i
t
s
 
 
 
 
/
/
/
 
s
t
o
r
e
d
 
d
e
c
k
 
v
a
l
u
e
 
s
a
y
s
 
o
t
h
e
r
w
i
s
e
.
 
g
a
m
e
m
d
 
h
a
s
 
n
o
 
s
u
c
h
 
c
o
u
p
l
i
n
g
 
—
 
t
h
e
 
d
e
c
k
 
 
 
 
/
/
/
 
h
e
i
g
h
t
 
t
h
e
r
e
 
i
s
 
t
e
r
r
a
i
n
 
p
l
u
s
 
a
 
c
o
n
s
t
a
n
t
 
g
a
t
e
d
 
o
n
l
y
 
o
n
 
t
h
e
 
m
o
v
e
r
'
s
 
o
w
n
 
 
 
 
/
/
/
 
O
n
B
r
i
d
g
e
 
b
y
t
e
 
(
`
O
b
j
e
c
t
C
l
a
s
s
:
:
S
e
t
H
e
i
g
h
t
`
 
0
x
0
0
5
F
5
F
A
0
)
 
—
 
s
o
 
t
e
s
t
s
 
 
 
 
/
/
/
 
n
e
e
d
 
t
o
 
b
e
 
a
b
l
e
 
t
o
 
b
u
i
l
d
 
t
h
e
 
d
e
c
o
u
p
l
e
d
 
s
t
a
t
e
 
t
o
 
p
r
o
v
e
 
t
h
e
 
m
o
v
e
r
'
s
 
h
e
i
g
h
t
 
 
 
 
/
/
/
 
i
s
 
i
m
m
u
n
e
 
t
o
 
i
t
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
s
e
t
_
b
r
i
d
g
e
_
c
e
l
l
_
d
e
c
o
u
p
l
e
d
_
f
o
r
_
t
e
s
t
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
e
l
f
,
 
 
 
 
 
 
 
 
x
:
 
u
1
6
,
 
 
 
 
 
 
 
 
y
:
 
u
1
6
,
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
:
 
u
8
,
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
:
 
b
o
o
l
,
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
:
 
b
o
o
l
,
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
:
 
u
8
,
 
 
 
 
 
 
 
 
t
r
a
n
s
i
t
i
o
n
:
 
b
o
o
l
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
<
 
s
e
l
f
.
w
i
d
t
h
 
&
&
 
y
 
<
 
s
e
l
f
.
h
e
i
g
h
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
d
x
 
=
 
y
 
a
s
 
u
s
i
z
e
 
*
 
s
e
l
f
.
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
+
 
x
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
s
t
o
r
e
_
c
e
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
P
a
t
h
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
w
a
l
k
a
b
l
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
w
a
l
k
a
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
s
t
r
u
c
t
u
r
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
m
a
r
k
e
r
_
0
x
8
0
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
a
n
s
i
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
l
e
v
e
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
_
d
e
c
k
_
l
e
v
e
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
l
o
p
e
_
t
y
p
e
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
u
b
e
_
i
n
d
e
x
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
w
_
b
r
i
d
g
e
_
t
u
b
e
_
c
e
l
l
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
A
n
 
A
*
 
s
e
a
r
c
h
 
n
o
d
e
:
 
b
e
i
n
g
 
e
x
p
a
n
d
e
d
,
 
h
e
l
d
 
a
s
 
a
n
 
e
x
p
a
n
s
i
o
n
'
s
 
c
h
e
a
p
e
s
t
 
c
h
i
l
d
,
/
/
/
 
o
r
 
i
n
 
t
h
e
 
o
p
e
n
 
l
i
s
t
.
#
[
d
e
r
i
v
e
(
D
e
b
u
g
,
 
C
l
o
n
e
,
 
C
o
p
y
)
]
s
t
r
u
c
t
 
A
S
t
a
r
N
o
d
e
 
{
 
 
 
 
/
/
/
 
B
i
n
a
r
y
3
2
 
t
o
t
a
l
:
 
g
 
p
l
u
s
 
t
h
e
 
h
e
u
r
i
s
t
i
c
.
 
T
h
e
 
o
p
e
n
 
l
i
s
t
 
o
r
d
e
r
s
 
b
y
 
i
t
 
a
l
o
n
e
.
 
 
 
 
f
_
c
o
s
t
:
 
f
3
2
,
 
 
 
 
/
/
/
 
B
i
n
a
r
y
3
2
 
c
o
s
t
 
f
r
o
m
 
t
h
e
 
s
t
a
r
t
.
 
 
 
 
g
_
c
o
s
t
:
 
f
3
2
,
 
 
 
 
/
/
/
 
C
e
l
l
 
c
o
o
r
d
i
n
a
t
e
s
.
 
 
 
 
x
:
 
u
1
6
,
 
 
 
 
y
:
 
u
1
6
,
 
 
 
 
/
/
/
 
P
a
t
h
 
h
e
i
g
h
t
 
a
t
 
t
h
i
s
 
n
o
d
e
 
—
 
u
s
e
d
 
f
o
r
 
b
r
i
d
g
e
-
a
w
a
r
e
 
r
o
u
t
i
n
g
.
 
 
 
 
/
/
/
 
G
r
o
u
n
d
-
o
n
l
y
 
s
e
a
r
c
h
e
s
 
c
a
r
r
y
 
g
r
o
u
n
d
_
l
e
v
e
l
 
t
h
r
o
u
g
h
o
u
t
.
 
 
 
 
h
e
i
g
h
t
:
 
i
1
6
,
 
 
 
 
/
/
/
 
L
a
y
e
r
 
f
l
a
g
 
d
e
c
i
d
e
d
 
a
t
 
p
u
s
h
-
t
i
m
e
 
f
r
o
m
 
p
r
e
d
e
c
e
s
s
o
r
.
h
e
i
g
h
t
 
v
s
 
t
h
i
s
 
c
e
l
l
,
 
 
 
 
/
/
/
 
m
a
t
c
h
i
n
g
 
g
a
m
e
m
d
.
e
x
e
'
s
 
p
u
s
h
-
t
i
m
e
 
l
a
y
e
r
 
s
e
l
e
c
t
i
o
n
.
 
U
s
e
d
 
a
t
 
p
o
p
-
t
i
m
e
 
f
o
r
 
 
 
 
/
/
/
 
c
l
o
s
e
d
-
l
i
s
t
 
m
a
r
k
i
n
g
 
a
n
d
 
f
o
r
 
`
r
e
c
o
n
s
t
r
u
c
t
_
p
a
t
h
_
d
u
a
l
`
 
a
r
r
a
y
 
s
e
l
e
c
t
i
o
n
 
 
 
 
/
/
/
 
s
o
 
s
t
o
r
a
g
e
 
a
n
d
 
r
e
t
r
i
e
v
a
l
 
a
l
w
a
y
s
 
a
g
r
e
e
 
(
f
i
x
e
s
 
b
r
i
d
g
e
h
e
a
d
 
t
r
a
n
s
i
t
i
o
n
 
 
 
 
/
/
/
 
c
e
l
l
s
 
w
h
e
r
e
 
p
o
p
-
t
i
m
e
 
r
e
-
d
e
r
i
v
a
t
i
o
n
 
f
r
o
m
 
o
w
n
 
h
e
i
g
h
t
 
w
o
u
l
d
 
d
i
v
e
r
g
e
)
.
 
 
 
 
o
n
_
b
r
i
d
g
e
:
 
b
o
o
l
,
}
/
/
/
 
T
h
e
 
h
e
u
r
i
s
t
i
c
 
`
A
S
t
a
r
_
c
r
e
a
t
e
_
n
o
d
e
`
 
a
d
d
s
:
 
`
S
q
r
t
_
A
p
p
r
o
x
`
 
(
`
0
x
0
0
4
C
A
C
4
0
`
)
 
o
f
/
/
/
 
t
h
e
 
c
e
l
l
'
s
 
w
h
o
l
e
-
c
e
l
l
 
o
f
f
s
e
t
 
t
o
 
t
h
e
 
g
o
a
l
 
s
q
u
a
r
e
d
 
a
n
d
 
s
u
m
m
e
d
 
i
n
 
3
2
-
b
i
t
/
/
/
 
i
n
t
e
g
e
r
s
 
(
`
0
x
0
0
4
2
A
5
4
A
.
.
0
x
0
0
4
2
A
5
9
0
`
)
.
/
/
/
/
/
/
 
I
n
t
e
n
t
i
o
n
a
l
l
y
 
*
*
i
n
a
d
m
i
s
s
i
b
l
e
*
*
 
u
n
d
e
r
 
u
n
i
f
o
r
m
 
e
d
g
e
 
c
o
s
t
:
 
w
h
e
n
 
b
o
t
h
 
d
x
 
a
n
d
/
/
/
 
d
y
 
a
r
e
 
n
o
n
z
e
r
o
,
 
E
u
c
l
i
d
e
a
n
 
o
v
e
r
e
s
t
i
m
a
t
e
s
 
t
h
e
 
t
r
u
e
 
m
i
n
i
m
u
m
 
p
a
t
h
 
c
o
s
t
/
/
/
 
(
w
h
i
c
h
 
i
s
 
`
m
a
x
(
d
x
,
 
d
y
)
`
 
s
t
e
p
s
 
s
i
n
c
e
 
o
n
e
 
d
i
a
g
o
n
a
l
 
s
t
e
p
 
c
o
v
e
r
s
 
b
o
t
h
 
a
x
e
s
 
f
o
r
/
/
/
 
t
h
e
 
s
a
m
e
 
p
r
i
c
e
)
.
 
T
h
e
 
o
r
i
g
i
n
a
l
 
e
n
g
i
n
e
 
a
c
c
e
p
t
s
 
t
h
i
s
 
i
n
a
d
m
i
s
s
i
b
i
l
i
t
y
 
—
 
A
*
/
/
/
 
t
r
a
d
e
s
 
o
p
t
i
m
a
l
i
t
y
 
f
o
r
 
s
h
o
r
t
e
r
 
e
x
p
a
n
s
i
o
n
,
 
a
n
d
 
t
h
e
 
r
e
s
u
l
t
i
n
g
 
p
a
t
h
 
g
e
o
m
e
t
r
y
/
/
/
 
i
s
 
p
a
r
t
 
o
f
 
t
h
e
 
e
n
g
i
n
e
'
s
 
c
h
a
r
a
c
t
e
r
.
 
T
h
e
 
t
a
b
l
e
 
r
o
o
t
 
n
e
v
e
r
 
e
x
c
e
e
d
s
 
t
h
e
 
e
x
a
c
t
/
/
/
 
o
n
e
.
f
n
 
h
e
u
r
i
s
t
i
c
(
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
g
o
a
l
:
 
(
u
1
6
,
 
u
1
6
)
)
 
-
>
 
f
3
2
 
{
 
 
 
 
l
e
t
 
d
x
 
=
 
i
3
2
:
:
f
r
o
m
(
c
e
l
l
.
0
 
a
s
 
i
1
6
)
 
-
 
i
3
2
:
:
f
r
o
m
(
g
o
a
l
.
0
 
a
s
 
i
1
6
)
;
 
 
 
 
l
e
t
 
d
y
 
=
 
i
3
2
:
:
f
r
o
m
(
c
e
l
l
.
1
 
a
s
 
i
1
6
)
 
-
 
i
3
2
:
:
f
r
o
m
(
g
o
a
l
.
1
 
a
s
 
i
1
6
)
;
 
 
 
 
l
e
t
 
s
q
u
a
r
e
s
 
=
 
d
y
.
w
r
a
p
p
i
n
g
_
m
u
l
(
d
y
)
.
w
r
a
p
p
i
n
g
_
a
d
d
(
d
x
.
w
r
a
p
p
i
n
g
_
m
u
l
(
d
x
)
)
;
    let root = sqrt_approx_f32(X87Chop53::load_i32(squares)).expect("an integer root is finite");
    f32::from_bits(root.bits())
}
f
n
 
a
p
p
l
y
_
s
e
a
r
c
h
_
m
a
r
k
e
r
_
c
o
s
t
(
 
 
 
 
s
t
e
p
_
c
o
s
t
:
 
i
3
2
,
 
 
 
 
m
a
r
k
e
r
_
o
v
e
r
l
a
y
:
 
O
p
t
i
o
n
<
&
S
e
a
r
c
h
M
a
r
k
e
r
O
v
e
r
l
a
y
>
,
 
 
 
 
d
e
s
t
i
n
a
t
i
o
n
:
 
(
u
1
6
,
 
u
1
6
)
,
)
 
-
>
 
i
3
2
 
{
 
 
 
 
i
f
 
m
a
r
k
e
r
_
o
v
e
r
l
a
y
.
i
s
_
s
o
m
e
_
a
n
d
(
|
o
v
e
r
l
a
y
|
 
o
v
e
r
l
a
y
.
c
o
n
t
a
i
n
s
(
d
e
s
t
i
n
a
t
i
o
n
)
)
 
{
 
 
 
 
 
 
 
 
s
t
e
p
_
c
o
s
t
 
*
 
S
E
A
R
C
H
_
M
A
R
K
E
R
_
C
O
S
T
_
M
U
L
T
I
P
L
I
E
R
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
s
t
e
p
_
c
o
s
t
 
 
 
 
}
}
/
/
/
 
T
e
s
t
 
r
e
c
e
i
v
e
r
 
o
v
e
r
 
a
 
b
a
r
e
 
`
P
a
t
h
G
r
i
d
`
:
 
c
l
a
s
s
 
0
 
w
h
e
r
e
 
t
h
e
 
g
r
o
u
n
d
 
p
l
a
n
e
 
i
s
/
/
/
 
w
a
l
k
a
b
l
e
,
 
7
 
e
l
s
e
w
h
e
r
e
,
 
a
n
d
 
n
o
 
t
h
r
e
a
t
.
 
A
*
 
b
e
h
a
v
i
o
u
r
 
t
e
s
t
s
 
a
s
k
 
i
t
 
i
n
 
p
l
a
c
e
 
o
f
/
/
/
 
a
 
F
o
o
t
;
 
i
t
 
p
o
r
t
s
 
n
o
 
`
C
a
n
_
E
n
t
e
r
_
C
e
l
l
`
,
 
w
h
i
c
h
 
`
w
o
r
l
d
:
:
o
b
j
e
c
t
_
e
n
t
r
y
`
 
o
w
n
s
.
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
p
u
b
(
c
r
a
t
e
)
 
s
t
r
u
c
t
 
W
a
l
k
a
b
l
e
E
n
t
r
y
<
'
a
>
 
{
 
 
 
 
g
r
i
d
:
 
&
'
a
 
P
a
t
h
G
r
i
d
,
 
 
 
 
c
e
l
l
s
:
 
O
p
t
i
o
n
<
&
'
a
 
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
>
,
}
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
i
m
p
l
<
'
a
>
 
W
a
l
k
a
b
l
e
E
n
t
r
y
<
'
a
>
 
{
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
n
e
w
(
g
r
i
d
:
 
&
'
a
 
P
a
t
h
G
r
i
d
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
g
r
i
d
,
 
c
e
l
l
s
:
 
N
o
n
e
 
}
 
 
 
 
}
}
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
i
m
p
l
 
S
e
a
r
c
h
F
o
o
t
E
n
t
r
y
 
f
o
r
 
W
a
l
k
a
b
l
e
E
n
t
r
y
<
'
_
>
 
{
 
 
 
 
f
n
 
c
l
a
s
s
i
f
y
(
&
s
e
l
f
,
 
q
u
e
r
y
:
 
S
e
a
r
c
h
E
n
t
r
y
Q
u
e
r
y
)
 
-
>
 
R
e
s
u
l
t
<
u
8
,
 
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
m
a
t
c
h
 
q
u
e
r
y
.
c
a
n
d
i
d
a
t
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
a
r
c
h
E
n
t
r
y
C
a
n
d
i
d
a
t
e
:
:
C
o
p
i
e
d
C
o
o
r
d
(
c
o
o
r
d
)
 
=
>
 
c
o
o
r
d
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
a
r
c
h
E
n
t
r
y
C
a
n
d
i
d
a
t
e
:
:
R
e
t
a
i
n
e
d
N
a
t
i
v
e
C
e
l
l
(
c
e
l
l
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
e
l
l
s
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
e
l
l
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
k
_
o
r
(
"
W
a
l
k
a
b
l
e
E
n
t
r
y
 
w
i
t
h
o
u
t
 
c
e
l
l
s
 
a
n
s
w
e
r
s
 
c
o
p
i
e
d
 
c
o
o
r
d
i
n
a
t
e
s
 
o
n
l
y
"
)
?
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
c
e
l
l
s
.
n
a
t
i
v
e
_
c
e
l
l
_
c
o
o
r
d
(
c
e
l
l
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
x
 
a
s
 
u
1
6
,
 
y
 
a
s
 
u
1
6
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
O
k
(
i
f
 
s
e
l
f
.
g
r
i
d
.
i
s
_
w
a
l
k
a
b
l
e
(
x
,
 
y
)
 
{
 
0
 
}
 
e
l
s
e
 
{
 
7
 
}
)
 
 
 
 
}
 
 
 
 
f
n
 
f
i
n
i
s
h
i
n
g
_
t
h
r
e
a
t
_
c
o
e
f
f
i
c
i
e
n
t
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
)
 
-
>
 
R
e
s
u
l
t
<
c
r
a
t
e
:
:
u
t
i
l
:
:
n
a
t
i
v
e
_
x
8
7
:
:
N
a
t
i
v
e
F
6
4
B
i
t
s
,
 
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
O
k
(
c
r
a
t
e
:
:
u
t
i
l
:
:
n
a
t
i
v
e
_
x
8
7
:
:
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
P
O
S
I
T
I
V
E
_
Z
E
R
O
)
 
 
 
 
}
 
 
 
 
f
n
 
f
i
n
i
s
h
i
n
g
_
h
o
u
s
e
_
t
h
r
e
a
t
(
&
s
e
l
f
,
 
_
c
o
o
r
d
:
 
(
i
1
6
,
 
i
1
6
)
)
 
-
>
 
R
e
s
u
l
t
<
i
3
2
,
 
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
O
k
(
0
)
 
 
 
 
}
 
 
 
 
f
n
 
h
i
e
r
a
r
c
h
y
_
h
o
u
s
e
_
t
h
r
e
a
t
(
&
s
e
l
f
,
 
_
p
a
d
d
e
d
_
i
n
d
e
x
:
 
i
3
2
)
 
-
>
 
R
e
s
u
l
t
<
i
3
2
,
 
S
t
r
i
n
g
>
 
{
 
 
 
 
 
 
 
 
O
k
(
0
)
 
 
 
 
}
}
/
/
/
 
A
 
g
r
o
u
n
d
 
s
e
a
r
c
h
 
o
v
e
r
 
`
g
r
i
d
`
 
a
s
k
i
n
g
 
[
`
W
a
l
k
a
b
l
e
E
n
t
r
y
`
]
:
 
t
h
e
 
c
e
l
l
s
 
f
r
o
m
/
/
/
 
s
t
a
r
t
 
t
o
 
g
o
a
l
,
 
b
o
t
h
 
i
n
c
l
u
s
i
v
e
,
 
o
r
 
`
N
o
n
e
`
.
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
p
u
b
 
f
n
 
f
i
n
d
_
p
a
t
h
(
g
r
i
d
:
 
&
P
a
t
h
G
r
i
d
,
 
s
t
a
r
t
:
 
(
u
1
6
,
 
u
1
6
)
,
 
g
o
a
l
:
 
(
u
1
6
,
 
u
1
6
)
)
 
-
>
 
O
p
t
i
o
n
<
V
e
c
<
(
u
1
6
,
 
u
1
6
)
>
>
 
{
 
 
 
 
l
e
t
 
s
t
e
p
s
 
=
 
a
s
t
a
r
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
g
r
i
d
,
 
 
 
 
 
 
 
 
s
t
a
r
t
,
 
 
 
 
 
 
 
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
G
r
o
u
n
d
,
 
 
 
 
 
 
 
 
g
o
a
l
,
 
 
 
 
 
 
 
 
&
A
S
t
a
r
O
p
t
i
o
n
s
:
:
n
e
w
(
&
W
a
l
k
a
b
l
e
E
n
t
r
y
:
:
n
e
w
(
g
r
i
d
)
)
,
 
 
 
 
)
 
 
 
 
.
o
k
(
)
?
;
 
 
 
 
S
o
m
e
(
s
t
e
p
s
.
i
n
t
o
_
i
t
e
r
(
)
.
m
a
p
(
|
s
|
 
(
s
.
r
x
,
 
s
.
r
y
)
)
.
c
o
l
l
e
c
t
(
)
)
}
/
/
/
 
A
 
p
a
t
h
'
s
 
c
e
l
l
s
 
a
n
d
 
t
h
e
 
m
o
v
e
m
e
n
t
 
l
a
y
e
r
 
o
f
 
e
a
c
h
 
c
e
l
l
,
 
i
n
d
e
x
-
a
l
i
g
n
e
d
.
p
u
b
 
t
y
p
e
 
L
a
y
e
r
e
d
P
a
t
h
 
=
 
(
V
e
c
<
(
u
1
6
,
 
u
1
6
)
>
,
 
V
e
c
<
M
o
v
e
m
e
n
t
L
a
y
e
r
>
)
;
p
u
b
(
c
r
a
t
e
)
 
f
n
 
f
i
n
d
_
l
a
y
e
r
e
d
_
p
a
t
h
_
m
a
r
k
e
r
(
 
 
 
 
g
r
i
d
:
 
&
P
a
t
h
G
r
i
d
,
 
 
 
 
s
t
a
r
t
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
s
t
a
r
t
_
l
a
y
e
r
:
 
M
o
v
e
m
e
n
t
L
a
y
e
r
,
 
 
 
 
g
o
a
l
:
 
(
u
1
6
,
 
u
1
6
)
,
 
 
 
 
h
i
e
r
a
r
c
h
y
:
 
O
p
t
i
o
n
<
(
H
i
e
r
a
r
c
h
y
G
a
t
e
<
'
_
>
,
 
&
m
u
t
 
R
o
u
t
e
P
r
o
g
r
e
s
s
)
>
,
 
 
 
 
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
:
 
O
p
t
i
o
n
<
&
R
e
s
o
l
v
e
d
T
e
r
r
a
i
n
G
r
i
d
>
,
 
 
 
 
m
a
r
k
e
r
_
o
v
e
r
l
a
y
:
 
O
p
t
i
o
n
<
&
S
e
a
r
c
h
M
a
r
k
e
r
O
v
e
r
l
a
y
>
,
 
 
 
 
f
a
c
t
s
:
 
M
o
v
e
r
S
e
a
r
c
h
F
a
c
t
s
<
'
_
>
,
)
 
-
>
 
R
e
s
u
l
t
<
V
e
c
<
L
a
y
e
r
e
d
P
a
t
h
S
t
e
p
>
,
 
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
>
 
{
 
 
 
 
i
f
 
!
m
a
t
c
h
e
s
!
(
s
t
a
r
t
_
l
a
y
e
r
,
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
G
r
o
u
n
d
 
|
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
B
r
i
d
g
e
)
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
E
r
r
(
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
:
:
C
e
l
l
S
e
a
r
c
h
E
x
h
a
u
s
t
e
d
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
(
h
i
e
r
a
r
c
h
y
_
g
a
t
e
,
 
p
r
o
g
r
e
s
s
)
 
=
 
h
i
e
r
a
r
c
h
y
.
u
n
z
i
p
(
)
;
 
 
 
 
a
s
t
a
r
_
s
e
a
r
c
h
_
a
l
o
n
g
_
r
o
u
t
e
(
 
 
 
 
 
 
 
 
g
r
i
d
,
 
 
 
 
 
 
 
 
s
t
a
r
t
,
 
 
 
 
 
 
 
 
s
t
a
r
t
_
l
a
y
e
r
,
 
 
 
 
 
 
 
 
g
o
a
l
,
 
 
 
 
 
 
 
 
&
A
S
t
a
r
O
p
t
i
o
n
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
h
i
e
r
a
r
c
h
y
_
g
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
m
a
r
k
e
r
_
o
v
e
r
l
a
y
,
 
 
 
 
 
 
 
 
 
 
 
 
u
r
g
e
n
c
y
:
 
f
a
c
t
s
.
u
r
g
e
n
c
y
,
            field: facts.field,
 
 
 
 
 
 
 
 
 
 
 
 
.
.
A
S
t
a
r
O
p
t
i
o
n
s
:
:
n
e
w
(
f
a
c
t
s
.
f
o
o
t
_
e
n
t
r
y
)
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
p
r
o
g
r
e
s
s
,
 
 
 
 
)
}
/
/
 
T
e
s
t
s
 
e
x
t
r
a
c
t
e
d
 
t
o
 
c
o
r
e
_
t
e
s
t
s
.
r
s
 
t
o
 
s
t
a
y
 
u
n
d
e
r
 
4
0
0
 
l
i
n
e
s
.
#
[
c
f
g
(
a
l
l
(
t
e
s
t
,
 
a
n
y
(
t
e
s
t
s
_
s
i
m
_
p
a
t
h
f
i
n
d
i
n
g
,
 
t
e
s
t
s
_
s
i
m
_
m
o
v
e
m
e
n
t
)
)
)
]
#
[
p
a
t
h
 
=
 
"
c
o
r
e
_
t
e
s
t
s
.
r
s
"
]
m
o
d
 
c
o
r
e
_
t
e
s
t
s
;
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
i
m
p
l
 
P
a
t
h
G
r
i
d
 
{
 
 
 
 
/
/
/
 
T
e
s
t
 
h
e
l
p
e
r
:
 
b
u
i
l
d
 
a
 
g
r
i
d
 
w
i
t
h
 
e
v
e
r
y
 
c
e
l
l
 
g
r
o
u
n
d
-
w
a
l
k
a
b
l
e
.
 
 
 
 
p
u
b
 
f
n
 
t
e
s
t
_
a
l
l
_
p
a
s
s
a
b
l
e
(
w
i
d
t
h
:
 
u
1
6
,
 
h
e
i
g
h
t
:
 
u
1
6
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
n
e
w
(
w
i
d
t
h
,
 
h
e
i
g
h
t
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
e
s
t
 
h
e
l
p
e
r
:
 
b
u
i
l
d
 
a
 
g
r
i
d
 
w
i
t
h
 
e
v
e
r
y
 
c
e
l
l
 
b
l
o
c
k
e
d
.
 
 
 
 
p
u
b
 
f
n
 
t
e
s
t
_
a
l
l
_
b
l
o
c
k
e
d
(
w
i
d
t
h
:
 
u
1
6
,
 
h
e
i
g
h
t
:
 
u
1
6
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
i
z
e
 
=
 
w
i
d
t
h
 
a
s
 
u
s
i
z
e
 
*
 
h
e
i
g
h
t
 
a
s
 
u
s
i
z
e
;
 
 
 
 
 
 
 
 
S
e
l
f
:
:
w
i
t
h
_
c
e
l
l
s
(
 
 
 
 
 
 
 
 
 
 
 
 
v
e
c
!
[
D
E
F
A
U
L
T
_
B
L
O
C
K
E
D
_
C
E
L
L
;
 
s
i
z
e
]
,
 
 
 
 
 
 
 
 
 
 
 
 
w
i
d
t
h
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
V
e
c
:
:
n
e
w
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
V
e
c
:
:
n
e
w
(
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
}
#
[
c
f
g
(
a
l
l
(
t
e
s
t
,
 
a
n
y
(
t
e
s
t
s
_
s
i
m
_
p
a
t
h
f
i
n
d
i
n
g
,
 
t
e
s
t
s
_
s
i
m
_
m
o
v
e
m
e
n
t
)
)
)
]
#
[
p
a
t
h
 
=
 
"
a
s
t
a
r
_
e
n
t
r
y
_
t
e
s
t
s
.
r
s
"
]
m
o
d
 
a
s
t
a
r
_
e
n
t
r
y
_
t
e
s
t
s
;