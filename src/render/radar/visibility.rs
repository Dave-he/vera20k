/
/
!
 
N
a
t
i
v
e
 
`
T
e
c
h
n
o
C
l
a
s
s
`
 
/
 
`
B
u
i
l
d
i
n
g
C
l
a
s
s
`
 
r
a
d
a
r
-
r
e
g
i
s
t
r
a
t
i
o
n
 
v
i
s
i
b
i
l
i
t
y
.
/
/
!
/
/
!
 
T
h
e
s
e
 
a
r
e
 
c
l
i
e
n
t
-
l
o
c
a
l
 
p
r
e
s
e
n
t
a
t
i
o
n
 
p
r
e
d
i
c
a
t
e
s
:
 
t
h
e
y
 
r
e
a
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
!
 
p
l
a
y
e
r
,
 
t
h
a
t
 
p
l
a
y
e
r
'
s
 
s
h
r
o
u
d
/
s
e
n
s
o
r
 
p
l
a
n
e
,
 
a
n
d
 
f
r
e
s
h
 
m
u
t
a
b
l
e
 
M
a
p
C
l
a
s
s
 
b
o
u
n
d
s
.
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
e
n
t
i
t
i
e
s
:
:
E
n
t
i
t
y
C
a
t
e
g
o
r
y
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
o
b
j
e
c
t
_
t
y
p
e
:
:
A
b
i
l
i
t
y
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
r
u
l
e
s
e
t
:
:
R
u
l
e
S
e
t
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
c
o
m
b
a
t
:
:
v
e
t
e
r
a
n
c
y
:
:
h
a
s
_
w
e
a
p
o
n
_
a
b
i
l
i
t
y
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
i
n
t
e
r
n
:
:
I
n
t
e
r
n
e
d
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
s
i
m
:
:
v
i
s
i
o
n
:
:
F
o
g
S
t
a
t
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
w
o
r
l
d
:
:
C
o
n
t
r
o
l
P
r
o
j
e
c
t
i
o
n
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
h
e
l
p
e
r
s
:
:
{
p
a
r
s
e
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
_
s
i
z
e
,
 
w
o
r
l
d
_
t
o
_
m
i
n
i
m
a
p
_
p
i
x
e
l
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
t
r
a
c
k
e
r
:
:
{
R
a
d
a
r
O
b
j
e
c
t
U
p
d
a
t
e
,
 
R
a
d
a
r
P
r
o
j
e
c
t
i
o
n
F
a
c
t
s
}
;
f
n
 
r
a
d
a
r
_
p
a
c
k
e
d
_
c
e
l
l
_
f
r
o
m
_
l
e
p
t
o
n
s
(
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
 
-
>
 
(
i
3
2
,
 
i
3
2
)
 
{
 
 
 
 
/
/
 
C
o
o
r
d
2
C
e
l
l
 
u
s
e
s
 
s
i
g
n
e
d
 
d
i
v
i
s
i
o
n
 
a
n
d
 
t
h
e
n
 
n
a
r
r
o
w
s
 
t
o
 
s
i
g
n
e
d
 
w
o
r
d
s
.
 
 
 
 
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
(
x
 
/
 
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
l
e
p
t
o
n
:
:
L
E
P
T
O
N
S
_
P
E
R
_
C
E
L
L
_
I
3
2
)
 
a
s
 
i
1
6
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
(
y
 
/
 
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
l
e
p
t
o
n
:
:
L
E
P
T
O
N
S
_
P
E
R
_
C
E
L
L
_
I
3
2
)
 
a
s
 
i
1
6
)
,
 
 
 
 
)
}
f
n
 
r
a
d
a
r
_
f
o
g
_
c
e
l
l
_
f
r
o
m
_
l
e
p
t
o
n
s
(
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
 
-
>
 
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
 
r
a
d
a
r
_
p
a
c
k
e
d
_
c
e
l
l
_
f
r
o
m
_
l
e
p
t
o
n
s
(
x
,
 
y
)
;
 
 
 
 
(
x
 
>
=
 
0
 
&
&
 
y
 
>
=
 
0
)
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
)
}
f
n
 
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
(
e
n
t
i
t
y
:
 
&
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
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
 
e
n
t
i
t
y
.
c
a
t
e
g
o
r
y
(
)
 
=
=
 
E
n
t
i
t
y
C
a
t
e
g
o
r
y
:
:
S
t
r
u
c
t
u
r
e
 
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
 
e
n
t
i
t
y
.
c
a
t
e
g
o
r
y
(
)
 
=
=
 
E
n
t
i
t
y
C
a
t
e
g
o
r
y
:
:
A
i
r
c
r
a
f
t
 
{
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
a
m
m
o
(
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
a
m
m
o
|
 
(
a
m
m
o
.
c
u
r
r
e
n
t
(
)
 
a
s
 
i
8
)
 
<
 
0
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
a
c
t
i
v
e
_
t
u
b
e
(
)
.
i
s
_
n
o
n
e
(
)
 
 
 
 
}
}
f
n
 
r
a
d
a
r
_
f
r
e
s
h
_
m
o
d
e
_
o
n
e
_
m
e
m
b
e
r
s
h
i
p
(
 
 
 
 
e
n
t
i
t
y
:
 
&
i
m
p
l
 
c
r
a
t
e
:
:
r
e
n
d
e
r
:
:
s
n
a
p
s
h
o
t
:
:
S
n
a
p
s
h
o
t
O
b
j
e
c
t
,
 
 
 
 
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
:
 
O
p
t
i
o
n
<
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
p
l
a
y
f
i
e
l
d
:
:
P
l
a
y
f
i
e
l
d
B
o
u
n
d
s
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
>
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
 
S
o
m
e
(
b
o
u
n
d
s
)
 
=
 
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
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
/
/
 
P
r
e
s
e
n
t
a
t
i
o
n
-
o
n
l
y
/
h
e
a
d
l
e
s
s
 
f
i
x
t
u
r
e
s
 
w
i
t
h
o
u
t
 
a
n
 
i
n
s
t
a
l
l
e
d
 
M
a
p
C
l
a
s
s
 
 
 
 
 
 
 
 
/
/
 
a
u
t
h
o
r
i
t
y
 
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
e
i
r
 
h
i
s
t
o
r
i
c
a
l
 
a
d
m
i
s
s
i
o
n
 
b
e
h
a
v
i
o
r
.
 
 
 
 
 
 
 
 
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
;
 
 
 
 
l
e
t
 
S
o
m
e
(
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
 
=
 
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
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
/
/
 
A
 
c
o
n
f
i
g
u
r
e
d
 
L
o
c
a
l
S
i
z
e
 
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
 
C
e
l
l
C
l
a
s
s
 
l
e
v
e
l
/
s
l
o
p
e
 
a
u
t
h
o
r
i
t
y
 
 
 
 
 
 
 
 
/
/
 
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
 
b
y
 
a
 
r
e
c
t
a
n
g
u
l
a
r
 
o
r
 
g
e
o
m
e
t
r
y
-
o
n
l
y
 
a
p
p
r
o
x
i
m
a
t
i
o
n
.
 
 
 
 
 
 
 
 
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
 
 
 
 
/
/
 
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
 
v
i
r
t
u
a
l
 
`
G
e
t
C
o
o
r
d
s
`
.
 
 
 
 
l
e
t
 
[
x
,
 
y
]
 
=
 
e
n
t
i
t
y
.
c
e
n
t
e
r
_
x
y
(
)
;
 
 
 
 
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
c
e
l
l
_
r
e
c
t
:
:
c
e
l
l
_
i
s
_
i
n
_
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
l
e
p
t
o
n
s
(
 
 
 
 
 
 
 
 
(
x
,
 
y
,
 
0
)
,
 
 
 
 
 
 
 
 
S
o
m
e
(
b
o
u
n
d
s
)
,
 
 
 
 
 
 
 
 
S
o
m
e
(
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
,
 
 
 
 
)
}
f
n
 
r
a
d
a
r
_
g
e
t
_
h
e
i
g
h
t
_
l
e
p
t
o
n
s
(
 
 
 
 
e
n
t
i
t
y
:
 
&
i
m
p
l
 
c
r
a
t
e
:
:
r
e
n
d
e
r
:
:
s
n
a
p
s
h
o
t
:
:
S
n
a
p
s
h
o
t
O
b
j
e
c
t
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
>
,
)
 
-
>
 
i
3
2
 
{
 
 
 
 
/
/
 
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
 
v
i
r
t
u
a
l
 
`
G
e
t
C
o
o
r
d
s
`
.
 
 
 
 
l
e
t
 
[
x
,
 
y
]
 
=
 
e
n
t
i
t
y
.
c
e
n
t
e
r
_
x
y
(
)
;
 
 
 
 
l
e
t
 
(
r
x
,
 
r
y
)
 
=
 
r
a
d
a
r
_
p
a
c
k
e
d
_
c
e
l
l
_
f
r
o
m
_
l
e
p
t
o
n
s
(
x
,
 
y
)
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
(
r
x
 
>
=
 
0
 
&
&
 
r
y
 
>
=
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
h
e
n
(
|
|
 
t
e
r
r
a
i
n
.
c
e
l
l
(
r
x
 
a
s
 
u
1
6
,
 
r
y
 
a
s
 
u
1
6
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
l
a
t
t
e
n
(
)
 
 
 
 
 
 
 
 
}
)
        .and_then(|cell| {
            crate::util::lepton::ground_height_leptons(cell.level, cell.slope_type, x, y).ok()
 
 
 
 
 
 
 
 
}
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
_
e
l
s
e
(
|
|
 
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
e
n
t
i
t
y
.
p
o
s
i
t
i
o
n
(
)
.
z
(
)
 
a
s
 
i
8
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
m
u
l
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
l
e
p
t
o
n
:
:
G
R
O
U
N
D
_
L
E
V
E
L
_
H
E
I
G
H
T
_
L
E
P
T
O
N
S
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
/
/
 
`
o
b
j
e
c
t
_
w
o
r
l
d
_
z
_
l
e
p
t
o
n
s
(
e
n
t
i
t
y
,
 
N
o
n
e
)
`
.
 
 
 
 
l
e
t
 
s
u
r
f
a
c
e
 
=
 
i
f
 
e
n
t
i
t
y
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
(
)
 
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
(
r
x
 
a
s
 
u
1
6
,
 
r
y
 
a
s
 
u
1
6
)
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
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
r
o
u
n
d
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
l
e
p
t
o
n
:
:
B
R
I
D
G
E
_
D
E
C
K
_
H
E
I
G
H
T
_
L
E
P
T
O
N
S
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
d
e
c
k
|
 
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
d
e
c
k
)
 
*
 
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
l
e
p
t
o
n
:
:
G
R
O
U
N
D
_
L
E
V
E
L
_
H
E
I
G
H
T
_
L
E
P
T
O
N
S
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
}
;
 
 
 
 
e
n
t
i
t
y
.
w
o
r
l
d
_
z
_
l
e
p
t
o
n
s
_
o
f
f
_
m
a
p
(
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
s
u
b
(
s
u
r
f
a
c
e
)
}
/
/
/
 
`
M
a
p
C
l
a
s
s
:
:
I
s
S
h
r
o
u
d
e
d
 
@
 
0
x
0
0
5
8
6
3
6
0
`
 
f
o
r
 
`
v
i
e
w
e
r
`
 
a
t
 
`
p
o
i
n
t
`
/
/
/
 
(
[
`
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
v
i
s
i
o
n
:
:
p
o
i
n
t
_
i
s
_
s
h
r
o
u
d
e
d
`
]
)
,
 
w
h
i
c
h
 
r
a
i
s
e
s
 
t
h
e
 
p
o
i
n
t
 
b
y
/
/
/
 
i
t
s
 
h
e
i
g
h
t
 
b
e
f
o
r
e
 
t
e
s
t
i
n
g
 
t
h
e
 
s
h
r
o
u
d
 
l
a
t
t
i
c
e
.
 
A
 
f
i
x
t
u
r
e
 
w
i
t
h
o
u
t
 
t
e
r
r
a
i
n
/
/
/
 
t
e
s
t
s
 
t
h
e
 
f
l
a
t
 
c
e
l
l
.
f
n
 
r
a
d
a
r
_
p
o
i
n
t
_
s
h
r
o
u
d
e
d
(
 
 
 
 
f
o
g
:
 
&
F
o
g
S
t
a
t
e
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
Q
u
e
r
y
<
'
_
>
>
,
 
 
 
 
v
i
e
w
e
r
:
 
I
n
t
e
r
n
e
d
I
d
,
 
 
 
 
p
o
i
n
t
:
 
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
c
o
m
p
o
n
e
n
t
s
:
:
D
r
i
v
e
C
o
o
r
d
,
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
m
a
t
c
h
 
c
e
l
l
s
 
{
 
 
 
 
 
 
 
 
S
o
m
e
(
c
e
l
l
s
)
 
=
>
 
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
v
i
s
i
o
n
:
:
p
o
i
n
t
_
i
s
_
s
h
r
o
u
d
e
d
(
f
o
g
,
 
c
e
l
l
s
,
 
v
i
e
w
e
r
,
 
p
o
i
n
t
)
,
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
r
a
d
a
r
_
f
o
g
_
c
e
l
l
_
f
r
o
m
_
l
e
p
t
o
n
s
(
p
o
i
n
t
.
x
,
 
p
o
i
n
t
.
y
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
(
r
x
,
 
r
y
)
|
 
!
f
o
g
.
i
s
_
c
e
l
l
_
r
e
v
e
a
l
e
d
(
v
i
e
w
e
r
,
 
r
x
,
 
r
y
)
)
,
 
 
 
 
}
}
/
/
/
 
R
e
n
d
e
r
C
e
l
l
P
i
x
e
l
'
s
 
s
h
r
o
u
d
 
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
6
5
5
D
0
6
.
.
0
x
0
0
6
5
5
D
5
B
`
)
:
 
I
s
S
h
r
o
u
d
e
d
/
/
/
 
a
t
 
a
 
r
a
d
a
r
 
C
e
l
l
'
s
 
c
e
n
t
r
e
 
r
a
i
s
e
d
 
t
o
 
i
t
s
 
f
l
o
o
r
 
(
`
0
x
0
0
5
7
8
0
8
0
`
)
,
 
w
h
i
c
h
 
i
s
/
/
/
 
[
`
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
v
i
s
i
o
n
:
:
c
e
l
l
_
i
s
_
s
h
r
o
u
d
e
d
`
]
.
 
A
 
f
i
x
t
u
r
e
 
w
i
t
h
o
u
t
 
t
e
r
r
a
i
n
/
/
/
 
t
e
s
t
s
 
t
h
e
 
f
l
a
t
 
c
e
l
l
.
p
u
b
(
s
u
p
e
r
)
 
f
n
 
r
a
d
a
r
_
c
e
l
l
_
s
h
r
o
u
d
e
d
(
 
 
 
 
f
o
g
:
 
&
F
o
g
S
t
a
t
e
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
Q
u
e
r
y
<
'
_
>
>
,
 
 
 
 
v
i
e
w
e
r
:
 
I
n
t
e
r
n
e
d
I
d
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
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
m
a
t
c
h
 
c
e
l
l
s
 
{
 
 
 
 
 
 
 
 
S
o
m
e
(
c
e
l
l
s
)
 
=
>
 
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
v
i
s
i
o
n
:
:
c
e
l
l
_
i
s
_
s
h
r
o
u
d
e
d
(
f
o
g
,
 
c
e
l
l
s
,
 
v
i
e
w
e
r
,
 
c
e
l
l
)
,
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
!
f
o
g
.
i
s
_
c
e
l
l
_
r
e
v
e
a
l
e
d
(
v
i
e
w
e
r
,
 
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
,
 
 
 
 
}
}
/
/
/
 
`
0
x
0
0
4
5
7
1
1
7
.
.
0
x
0
0
4
5
7
1
4
B
`
:
 
I
s
S
h
r
o
u
d
e
d
 
a
t
 
t
h
e
 
L
o
c
a
t
i
o
n
 
(
`
+
0
x
9
C
`
)
,
 
t
h
e
n
 
a
t
/
/
/
 
t
h
e
 
L
o
c
a
t
i
o
n
 
p
l
u
s
 
`
(
d
i
m
e
n
s
i
o
n
 
-
 
1
)
`
 
c
e
l
l
s
 
a
l
o
n
g
 
e
a
c
h
 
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
 
a
x
i
s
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
5
E
C
9
0
`
 
w
i
d
t
h
,
 
`
0
x
0
0
4
5
E
C
A
0
`
 
h
e
i
g
h
t
)
,
 
a
t
 
t
h
e
 
L
o
c
a
t
i
o
n
'
s
 
Z
.
f
n
 
r
a
d
a
r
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
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
(
 
 
 
 
f
o
g
:
 
&
F
o
g
S
t
a
t
e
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
Q
u
e
r
y
<
'
_
>
>
,
 
 
 
 
l
o
c
a
l
_
o
w
n
e
r
:
 
I
n
t
e
r
n
e
d
I
d
,
 
 
 
 
l
o
c
a
t
i
o
n
:
 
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
c
o
m
p
o
n
e
n
t
s
:
:
D
r
i
v
e
C
o
o
r
d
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
 
(
u
3
2
,
 
u
3
2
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
 
f
a
r
 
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
c
o
m
p
o
n
e
n
t
s
:
:
D
r
i
v
e
C
o
o
r
d
 
{
 
 
 
 
 
 
 
 
x
:
 
l
o
c
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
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
a
d
d
(
(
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
0
 
a
s
 
i
3
2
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
s
u
b
(
1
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
m
u
l
(
2
5
6
)
)
,
 
 
 
 
 
 
 
 
y
:
 
l
o
c
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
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
a
d
d
(
(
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
1
 
a
s
 
i
3
2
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
s
u
b
(
1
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
m
u
l
(
2
5
6
)
)
,
 
 
 
 
 
 
 
 
z
:
 
l
o
c
a
t
i
o
n
.
z
,
 
 
 
 
}
;
 
 
 
 
r
a
d
a
r
_
p
o
i
n
t
_
s
h
r
o
u
d
e
d
(
f
o
g
,
 
c
e
l
l
s
,
 
l
o
c
a
l
_
o
w
n
e
r
,
 
l
o
c
a
t
i
o
n
)
 
 
 
 
 
 
 
 
&
&
 
r
a
d
a
r
_
p
o
i
n
t
_
s
h
r
o
u
d
e
d
(
f
o
g
,
 
c
e
l
l
s
,
 
l
o
c
a
l
_
o
w
n
e
r
,
 
f
a
r
)
}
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
s
u
p
e
r
)
 
s
t
r
u
c
t
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
{
 
 
 
 
p
u
b
 
v
i
s
i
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
 
o
u
t
_
c
o
d
e
:
 
u
8
,
}
i
m
p
l
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
{
 
 
 
 
c
o
n
s
t
 
H
I
D
D
E
N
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
 
 
 
 
 
 
 
 
v
i
s
i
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
 
 
 
 
 
 
 
 
o
u
t
_
c
o
d
e
:
 
0
,
 
 
 
 
}
;
 
 
 
 
c
o
n
s
t
 
V
I
S
I
B
L
E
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
 
 
 
 
 
 
 
 
v
i
s
i
b
l
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
o
u
t
_
c
o
d
e
:
 
0
,
 
 
 
 
}
;
}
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
s
u
p
e
r
)
 
s
t
r
u
c
t
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
p
u
b
 
t
y
p
e
_
i
n
v
i
s
i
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
 
s
i
n
k
i
n
g
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
o
b
j
e
c
t
_
a
l
i
v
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
 
i
n
_
l
i
m
b
o
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
s
h
r
o
u
d
e
d
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
c
l
o
a
k
_
s
t
a
t
e
:
 
i
3
2
,
 
 
 
 
p
u
b
 
h
a
s
_
s
e
n
s
o
r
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
h
e
 
c
u
r
r
e
n
t
 
p
l
a
y
e
r
'
s
 
h
o
u
s
e
 
a
s
k
s
 
(
`
P
l
a
y
e
r
P
t
r
-
>
I
s
A
l
l
i
e
d
W
i
t
h
(
O
w
n
e
r
)
`
,
 
 
 
 
/
/
/
 
`
0
x
0
0
7
0
D
3
9
4
`
,
 
`
H
o
u
s
e
C
l
a
s
s
:
:
I
s
A
l
l
i
e
d
W
i
t
h
 
@
 
0
x
0
0
4
F
9
A
5
0
`
)
.
 
 
 
 
p
u
b
 
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
h
e
i
g
h
t
_
l
e
p
t
o
n
s
:
 
i
3
2
,
 
 
 
 
p
u
b
 
v
e
t
e
r
a
n
_
r
a
d
a
r
_
i
n
v
i
s
i
b
l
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
 
M
o
b
i
l
e
 
v
i
r
t
u
a
l
 
+
0
x
3
2
4
 
@
 
0
x
0
0
7
0
D
1
D
0
,
 
i
n
 
n
a
t
i
v
e
 
b
r
a
n
c
h
 
o
r
d
e
r
.
 
I
t
s
 
F
o
g
 
o
f
/
/
/
 
W
a
r
 
a
r
m
 
(
`
0
x
0
0
7
0
D
3
5
0
.
.
0
x
0
0
7
0
D
3
8
4
`
:
 
s
c
e
n
a
r
i
o
 
f
l
a
g
 
`
0
x
1
0
0
0
`
 
a
n
d
 
a
 
f
o
g
g
e
d
/
/
/
 
L
o
c
a
t
i
o
n
)
 
n
e
v
e
r
 
a
p
p
l
i
e
s
:
 
t
h
e
 
f
o
g
 
t
e
s
t
 
i
t
 
c
a
l
l
s
,
 
`
0
x
0
0
5
8
6
5
E
0
`
,
 
i
s
/
/
/
 
`
x
o
r
 
a
l
,
 
a
l
;
 
r
e
t
 
4
`
 
i
n
 
Y
R
,
 
s
o
 
n
o
 
f
a
c
t
 
s
t
a
n
d
s
 
f
o
r
 
i
t
 
h
e
r
e
.
p
u
b
(
s
u
p
e
r
)
 
f
n
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
f
a
c
t
s
:
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
,
 
 
 
 
d
i
s
c
o
v
e
r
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
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
{
 
 
 
 
i
f
 
f
a
c
t
s
.
t
y
p
e
_
i
n
v
i
s
i
b
l
e
 
|
|
 
f
a
c
t
s
.
s
i
n
k
i
n
g
 
|
|
 
!
f
a
c
t
s
.
o
b
j
e
c
t
_
a
l
i
v
e
 
|
|
 
f
a
c
t
s
.
i
n
_
l
i
m
b
o
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
H
I
D
D
E
N
;
 
 
 
 
}
 
 
 
 
i
f
 
f
a
c
t
s
.
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
b
l
e
:
 
d
i
s
c
o
v
e
r
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
_
c
o
d
e
:
 
0
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
}
 
 
 
 
i
f
 
!
f
a
c
t
s
.
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
H
I
D
D
E
N
;
 
 
 
 
}
 
 
 
 
l
e
t
 
n
e
e
d
s
_
s
e
n
s
o
r
 
=
 
f
a
c
t
s
.
c
l
o
a
k
_
s
t
a
t
e
 
=
=
 
2
 
 
 
 
 
 
 
 
|
|
 
f
a
c
t
s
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
p
t
o
n
s
 
<
 
-
2
0
 
 
 
 
 
 
 
 
|
|
 
f
a
c
t
s
.
v
e
t
e
r
a
n
_
r
a
d
a
r
_
i
n
v
i
s
i
b
l
e
 
 
 
 
 
 
 
 
|
|
 
f
a
c
t
s
.
s
h
r
o
u
d
e
d
;
 
 
 
 
i
f
 
!
n
e
e
d
s
_
s
e
n
s
o
r
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
V
I
S
I
B
L
E
;
 
 
 
 
}
 
 
 
 
i
f
 
!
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
e
n
s
o
r
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
H
I
D
D
E
N
;
 
 
 
 
}
 
 
 
 
l
e
t
 
o
u
t
_
c
o
d
e
 
=
 
 
 
 
 
 
 
 
i
f
 
!
f
a
c
t
s
.
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
 
&
&
 
!
f
a
c
t
s
.
v
e
t
e
r
a
n
_
r
a
d
a
r
_
i
n
v
i
s
i
b
l
e
 
&
&
 
!
f
a
c
t
s
.
s
h
r
o
u
d
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
f
a
c
t
s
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
p
t
o
n
s
 
<
 
-
2
0
 
{
 
2
 
}
 
e
l
s
e
 
{
 
1
 
}
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
0
 
 
 
 
 
 
 
 
}
;
 
 
 
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
{
 
 
 
 
 
 
 
 
v
i
s
i
b
l
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
o
u
t
_
c
o
d
e
,
 
 
 
 
}
}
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
s
u
p
e
r
)
 
s
t
r
u
c
t
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
p
u
b
 
t
y
p
e
_
i
n
v
i
s
i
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
 
i
n
_
l
i
m
b
o
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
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
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
c
l
o
a
k
_
s
t
a
t
e
:
 
i
3
2
,
 
 
 
 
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
C
l
a
s
s
+
0
x
6
E
D
,
 
t
h
e
 
f
a
d
e
 
s
t
a
g
e
.
 
 
 
 
p
u
b
 
b
u
i
l
d
i
n
g
_
c
l
o
a
k
_
s
t
a
g
e
:
 
u
8
,
 
 
 
 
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
C
l
a
s
s
+
0
x
6
E
7
,
 
t
h
e
 
F
o
g
O
f
W
a
r
 
f
r
e
e
z
e
 
f
l
a
g
 
s
e
t
 
b
y
 
t
h
e
 
f
o
g
g
e
d
-
o
b
j
e
c
t
 
 
 
 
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
 
(
`
0
x
0
0
4
D
1
0
D
5
`
)
:
 
`
f
r
e
e
z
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
i
n
_
f
o
g
`
 
a
n
d
 
`
c
l
e
a
n
_
f
o
g
`
 
 
 
 
/
/
/
 
k
e
e
p
 
i
t
 
a
s
 
`
F
o
g
S
t
a
t
e
:
:
i
s
_
o
b
j
e
c
t
_
f
o
g
g
e
d
`
 
f
o
r
 
t
h
e
 
l
o
c
a
l
 
p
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
o
g
g
e
d
:
 
b
o
o
l
,
 
 
 
 
p
u
b
 
h
a
s
_
s
e
n
s
o
r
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
h
e
 
c
u
r
r
e
n
t
 
p
l
a
y
e
r
'
s
 
h
o
u
s
e
 
a
s
k
s
 
(
`
P
l
a
y
e
r
P
t
r
-
>
I
s
A
l
l
i
e
d
W
i
t
h
(
O
w
n
e
r
)
`
,
 
 
 
 
/
/
/
 
`
0
x
0
0
4
5
7
1
9
6
`
,
 
`
H
o
u
s
e
C
l
a
s
s
:
:
I
s
A
l
l
i
e
d
W
i
t
h
 
@
 
0
x
0
0
4
F
9
A
5
0
`
)
.
 
 
 
 
p
u
b
 
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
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
 
B
u
i
l
d
i
n
g
 
o
v
e
r
r
i
d
e
 
+
0
x
3
2
4
 
@
 
0
x
0
0
4
5
7
0
2
0
,
 
d
i
s
t
i
n
c
t
 
f
r
o
m
 
t
h
e
 
m
o
b
i
l
e
 
b
o
d
y
.
p
u
b
(
s
u
p
e
r
)
 
f
n
 
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
f
a
c
t
s
:
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
,
 
 
 
 
d
i
s
c
o
v
e
r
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
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
{
 
 
 
 
i
f
 
f
a
c
t
s
.
t
y
p
e
_
i
n
v
i
s
i
b
l
e
 
|
|
 
f
a
c
t
s
.
i
n
_
l
i
m
b
o
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
H
I
D
D
E
N
;
 
 
 
 
}
 
 
 
 
i
f
 
f
a
c
t
s
.
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
b
l
e
:
 
d
i
s
c
o
v
e
r
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
_
c
o
d
e
:
 
0
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
}
 
 
 
 
i
f
 
!
f
a
c
t
s
.
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
H
I
D
D
E
N
;
 
 
 
 
}
 
 
 
 
i
f
 
f
a
c
t
s
.
c
l
o
a
k
_
s
t
a
t
e
 
!
=
 
2
 
 
 
 
 
 
 
 
&
&
 
f
a
c
t
s
.
b
u
i
l
d
i
n
g
_
c
l
o
a
k
_
s
t
a
g
e
 
!
=
 
1
5
 
 
 
 
 
 
 
 
&
&
 
!
f
a
c
t
s
.
f
o
g
g
e
d
 
 
 
 
 
 
 
 
&
&
 
!
f
a
c
t
s
.
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
 
 
 
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
V
I
S
I
B
L
E
;
 
 
 
 
}
 
 
 
 
i
f
 
!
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
e
n
s
o
r
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
H
I
D
D
E
N
;
 
 
 
 
}
 
 
 
 
l
e
t
 
o
u
t
_
c
o
d
e
 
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
 
 
 
 
 
 
 
 
!
f
a
c
t
s
.
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
 
&
&
 
!
f
a
c
t
s
.
f
o
g
g
e
d
 
&
&
 
!
f
a
c
t
s
.
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
,
 
 
 
 
)
;
 
 
 
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
{
 
 
 
 
 
 
 
 
v
i
s
i
b
l
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
o
u
t
_
c
o
d
e
,
 
 
 
 
}
}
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
s
u
p
e
r
)
 
e
n
u
m
 
R
a
d
a
r
R
e
g
i
s
t
r
a
t
i
o
n
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
M
o
b
i
l
e
(
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
)
,
 
 
 
 
B
u
i
l
d
i
n
g
(
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
)
,
}
i
m
p
l
 
R
a
d
a
r
R
e
g
i
s
t
r
a
t
i
o
n
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
e
v
a
l
u
a
t
e
(
s
e
l
f
,
 
d
i
s
c
o
v
e
r
e
d
:
 
b
o
o
l
)
 
-
>
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
M
o
b
i
l
e
(
f
a
c
t
s
)
 
=
>
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
f
a
c
t
s
,
 
d
i
s
c
o
v
e
r
e
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
B
u
i
l
d
i
n
g
(
f
a
c
t
s
)
 
=
>
 
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
f
a
c
t
s
,
 
d
i
s
c
o
v
e
r
e
d
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
p
u
b
(
s
u
p
e
r
)
 
f
n
 
b
u
i
l
d
_
r
a
d
a
r
_
o
b
j
e
c
t
_
u
p
d
a
t
e
(
 
 
 
 
e
n
t
i
t
y
:
 
&
i
m
p
l
 
c
r
a
t
e
:
:
r
e
n
d
e
r
:
:
s
n
a
p
s
h
o
t
:
:
S
n
a
p
s
h
o
t
O
b
j
e
c
t
,
 
 
 
 
l
o
c
a
l
_
o
w
n
e
r
:
 
O
p
t
i
o
n
<
I
n
t
e
r
n
e
d
I
d
>
,
 
 
 
 
f
o
g
:
 
&
F
o
g
S
t
a
t
e
,
 
 
 
 
a
l
l
i
a
n
c
e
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
s
i
m
:
:
h
o
u
s
e
_
d
i
p
l
o
m
a
c
y
:
:
H
o
u
s
e
A
l
l
i
a
n
c
e
s
,
 
 
 
 
f
u
l
l
_
v
i
s
i
b
i
l
i
t
y
:
 
b
o
o
l
,
 
 
 
 
c
o
n
t
r
o
l
:
 
&
C
o
n
t
r
o
l
P
r
o
j
e
c
t
i
o
n
<
'
_
>
,
 
 
 
 
r
u
l
e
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
R
u
l
e
S
e
t
>
,
 
 
 
 
i
n
t
e
r
n
e
r
:
 
O
p
t
i
o
n
<
&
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
i
n
t
e
r
n
:
:
S
t
r
i
n
g
I
n
t
e
r
n
e
r
>
,
 
 
 
 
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
:
 
R
a
d
a
r
P
r
o
j
e
c
t
i
o
n
F
a
c
t
s
,
 
 
 
 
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
:
 
O
p
t
i
o
n
<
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
p
l
a
y
f
i
e
l
d
:
:
P
l
a
y
f
i
e
l
d
B
o
u
n
d
s
>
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
Q
u
e
r
y
<
'
_
>
>
,
)
 
-
>
 
R
a
d
a
r
O
b
j
e
c
t
U
p
d
a
t
e
 
{
 
 
 
 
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
d
_
t
e
r
r
a
i
n
 
=
 
c
e
l
l
s
.
m
a
p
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
Q
u
e
r
y
:
:
t
e
r
r
a
i
n
)
;
 
 
 
 
l
e
t
 
o
b
j
e
c
t
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
.
z
i
p
(
i
n
t
e
r
n
e
r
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
(
r
u
l
e
s
,
 
i
n
t
e
r
n
e
r
)
|
 
i
n
t
e
r
n
e
r
.
o
b
j
e
c
t
_
t
y
p
e
(
e
n
t
i
t
y
.
t
y
p
e
_
r
e
f
(
)
,
 
r
u
l
e
s
)
)
;
 
 
 
 
l
e
t
 
[
r
a
w
_
x
,
 
r
a
w
_
y
]
 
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
g
r
o
u
n
d
_
p
o
s
e
:
:
p
o
s
i
t
i
o
n
_
w
o
r
l
d
_
x
y
(
e
n
t
i
t
y
.
p
o
s
i
t
i
o
n
(
)
)
;
 
 
 
 
l
e
t
 
o
r
i
g
i
n
 
=
 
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
n
a
t
i
v
e
_
s
u
r
f
a
c
e
.
m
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
s
c
r
e
e
n
_
x
,
 
s
c
r
e
e
n
_
y
)
 
=
 
e
n
t
i
t
y
.
s
c
r
e
e
n
_
p
o
s
i
t
i
o
n
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
c
r
e
e
n
_
y
 
=
 
s
c
r
e
e
n
_
y
 
-
 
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
e
r
r
a
i
n
:
:
T
I
L
E
_
H
E
I
G
H
T
 
/
 
2
.
0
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
 
w
o
r
l
d
_
t
o
_
m
i
n
i
m
a
p
_
p
i
x
e
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
c
r
e
e
n
_
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
c
r
e
e
n
_
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
w
o
r
l
d
_
o
r
i
g
i
n
_
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
w
o
r
l
d
_
o
r
i
g
i
n
_
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
w
o
r
l
d
_
w
i
d
t
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
w
o
r
l
d
_
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
a
p
_
o
f
f
s
e
t
_
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
a
p
_
o
f
f
s
e
t
_
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
a
p
_
p
i
x
e
l
_
w
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
a
p
_
p
i
x
e
l
_
h
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
(
x
 
a
s
 
i
3
2
,
 
y
 
a
s
 
i
3
2
)
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
/
/
 
T
e
c
h
n
o
C
l
a
s
s
+
0
x
4
A
0
 
p
a
s
s
e
s
 
c
l
a
m
p
=
0
 
t
o
 
F
U
N
_
0
0
6
5
5
7
F
0
.
 
 
 
 
 
 
 
 
|
s
u
r
f
a
c
e
|
 
s
u
r
f
a
c
e
.
w
o
r
l
d
_
t
o
_
s
u
r
f
a
c
e
_
p
i
x
e
l
(
r
a
w
_
x
,
 
r
a
w
_
y
,
 
f
a
l
s
e
)
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
f
a
c
t
s
 
=
 
e
n
t
i
t
y
.
r
a
d
a
r
(
)
;
 
 
 
 
l
e
t
 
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
 
=
 
f
a
c
t
s
.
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
;
 
 
 
 
l
e
t
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
 
=
 
l
o
c
a
l
_
o
w
n
e
r
 
 
 
 
 
 
 
 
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
l
o
c
a
l
_
o
w
n
e
r
|
 
c
o
n
t
r
o
l
.
n
a
t
i
v
e
_
p
l
a
y
e
r
_
o
n
(
e
n
t
i
t
y
.
o
w
n
e
r
(
)
,
 
S
o
m
e
(
l
o
c
a
l
_
o
w
n
e
r
)
)
)
;
 
 
 
 
l
e
t
 
[
c
o
o
r
d
_
x
,
 
c
o
o
r
d
_
y
]
 
=
 
e
n
t
i
t
y
.
c
e
n
t
e
r
_
x
y
(
)
;
 
 
 
 
l
e
t
 
c
u
r
r
e
n
t
_
c
e
l
l
 
=
 
r
a
d
a
r
_
f
o
g
_
c
e
l
l
_
f
r
o
m
_
l
e
p
t
o
n
s
(
c
o
o
r
d
_
x
,
 
c
o
o
r
d
_
y
)
;
 
 
 
 
/
/
 
T
h
e
 
t
y
p
e
-
5
 
c
a
l
l
 
a
t
 
`
0
x
0
0
7
0
D
A
9
5
.
.
0
x
0
0
7
0
D
A
D
7
`
 
c
o
n
v
e
r
t
s
 
r
a
w
 
O
b
j
e
c
t
+
0
x
9
C
,
 
 
 
 
/
/
 
n
o
t
 
B
u
i
l
d
i
n
g
C
l
a
s
s
'
s
 
c
e
n
t
r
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
 
+
0
x
3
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
.
 
 
 
 
l
e
t
 
e
v
e
n
t
_
s
o
u
r
c
e
_
c
e
l
l
 
=
 
r
a
d
a
r
_
f
o
g
_
c
e
l
l
_
f
r
o
m
_
l
e
p
t
o
n
s
(
r
a
w
_
x
,
 
r
a
w
_
y
)
;
 
 
 
 
/
/
 
`
T
e
c
h
n
o
C
l
a
s
s
:
:
I
d
l
e
A
n
i
m
D
i
s
p
a
t
c
h
 
@
 
0
x
0
0
7
0
D
A
7
9
.
.
0
x
0
0
7
0
D
A
D
7
`
 
r
e
j
e
c
t
s
 
a
 
 
 
 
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
 
o
b
j
e
c
t
 
w
h
i
l
e
 
i
t
s
 
s
i
g
n
e
d
 
`
+
0
x
6
8
4
`
 
b
y
t
e
 
i
s
 
n
o
n
n
e
g
a
t
i
v
e
.
 
F
o
r
 
 
 
 
/
/
 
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
 
t
h
a
t
 
b
y
t
e
 
i
s
 
t
h
e
 
a
c
t
i
v
e
 
T
u
b
e
C
l
a
s
s
 
i
n
d
e
x
;
 
A
i
r
c
r
a
f
t
 
u
s
e
s
 
t
h
e
 
 
 
 
/
/
 
s
a
m
e
 
i
n
h
e
r
i
t
e
d
 
b
y
t
e
 
a
s
 
i
t
s
 
f
i
n
i
t
e
 
c
u
r
r
e
n
t
-
a
m
m
o
 
v
a
l
u
e
.
 
B
u
i
l
d
i
n
g
s
 
d
o
 
n
o
t
 
 
 
 
/
/
 
c
a
r
r
y
 
t
h
e
 
F
o
o
t
C
l
a
s
s
 
f
l
a
g
 
a
n
d
 
b
y
p
a
s
s
 
t
h
i
s
 
p
r
e
f
i
l
t
e
r
.
 
 
 
 
l
e
t
 
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
 
=
 
f
a
c
t
s
.
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
;
 
 
 
 
l
e
t
 
d
i
s
c
o
v
e
r
y
_
o
b
s
e
r
v
e
d
 
=
 
f
u
l
l
_
v
i
s
i
b
i
l
i
t
y
 
 
 
 
 
 
 
 
|
|
 
l
o
c
a
l
_
o
w
n
e
r
.
i
s
_
n
o
n
e
(
)
 
 
 
 
 
 
 
 
|
|
 
l
o
c
a
l
_
o
w
n
e
r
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
o
c
a
l
_
o
w
n
e
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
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
(
r
x
,
 
r
y
)
|
 
f
o
g
.
i
s
_
c
e
l
l
_
r
e
v
e
a
l
e
d
(
l
o
c
a
l
_
o
w
n
e
r
,
 
r
x
,
 
r
y
)
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
/
/
 
B
o
t
h
 
b
o
d
i
e
s
 
t
e
s
t
 
t
h
e
 
L
o
c
a
t
i
o
n
 
(
`
+
0
x
9
C
`
)
,
 
n
o
t
 
G
e
t
C
o
o
r
d
s
:
 
m
o
b
i
l
e
 
 
 
 
/
/
 
`
0
x
0
0
7
0
D
3
0
E
.
.
0
x
0
0
7
0
D
3
4
B
`
,
 
B
u
i
l
d
i
n
g
 
`
0
x
0
0
4
5
7
1
1
7
.
.
0
x
0
0
4
5
7
1
4
B
`
.
 
 
 
 
l
e
t
 
l
o
c
a
t
i
o
n
 
=
 
f
a
c
t
s
.
l
o
c
a
t
i
o
n
(
)
;
 
 
 
 
l
e
t
 
s
h
r
o
u
d
e
d
 
=
 
!
f
u
l
l
_
v
i
s
i
b
i
l
i
t
y
 
 
 
 
 
 
 
 
&
&
 
l
o
c
a
l
_
o
w
n
e
r
 
 
 
 
 
 
 
 
 
 
 
 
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
o
c
a
l
_
o
w
n
e
r
|
 
r
a
d
a
r
_
p
o
i
n
t
_
s
h
r
o
u
d
e
d
(
f
o
g
,
 
c
e
l
l
s
,
 
l
o
c
a
l
_
o
w
n
e
r
,
 
l
o
c
a
t
i
o
n
)
)
;
 
 
 
 
l
e
t
 
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
 
=
 
!
f
u
l
l
_
v
i
s
i
b
i
l
i
t
y
 
 
 
 
 
 
 
 
&
&
 
l
o
c
a
l
_
o
w
n
e
r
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
o
c
a
l
_
o
w
n
e
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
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
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
(
f
o
g
,
 
c
e
l
l
s
,
 
l
o
c
a
l
_
o
w
n
e
r
,
 
l
o
c
a
t
i
o
n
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
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
l
e
t
 
h
a
s
_
s
e
n
s
o
r
 
=
 
f
u
l
l
_
v
i
s
i
b
i
l
i
t
y
 
 
 
 
 
 
 
 
|
|
 
l
o
c
a
l
_
o
w
n
e
r
.
i
s
_
n
o
n
e
(
)
 
 
 
 
 
 
 
 
|
|
 
l
o
c
a
l
_
o
w
n
e
r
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
o
c
a
l
_
o
w
n
e
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
u
r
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
(
r
x
,
 
r
y
)
|
 
f
o
g
.
h
a
s
_
s
e
n
s
o
r
_
f
o
r
_
h
o
u
s
e
(
l
o
c
a
l
_
o
w
n
e
r
,
 
r
x
,
 
r
y
)
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
l
e
t
 
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
 
=
 
f
u
l
l
_
v
i
s
i
b
i
l
i
t
y
 
 
 
 
 
 
 
 
|
|
 
l
o
c
a
l
_
o
w
n
e
r
.
i
s
_
n
o
n
e
(
)
 
 
 
 
 
 
 
 
|
|
 
l
o
c
a
l
_
o
w
n
e
r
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
o
c
a
l
_
o
w
n
e
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
o
w
n
e
r
(
)
 
=
=
 
l
o
c
a
l
_
o
w
n
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
i
n
t
e
r
n
e
r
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
i
n
t
e
r
n
e
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
l
l
i
a
n
c
e
s
.
i
s
_
a
l
l
i
e
d
(
i
n
t
e
r
n
e
r
,
 
l
o
c
a
l
_
o
w
n
e
r
,
 
e
n
t
i
t
y
.
o
w
n
e
r
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
l
e
t
 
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
t
y
p
e
_
i
n
v
i
s
i
b
l
e
 
=
 
 
 
 
 
 
 
 
o
b
j
e
c
t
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
b
j
e
c
t
|
 
o
b
j
e
c
t
.
i
n
v
i
s
i
b
l
e
 
|
|
 
o
b
j
e
c
t
.
i
n
v
i
s
i
b
l
e
_
i
n
_
g
a
m
e
)
;
 
 
 
 
l
e
t
 
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
 
=
 
 
 
 
 
 
 
 
r
a
d
a
r
_
f
r
e
s
h
_
m
o
d
e
_
o
n
e
_
m
e
m
b
e
r
s
h
i
p
(
e
n
t
i
t
y
,
 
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
)
;
 
 
 
 
l
e
t
 
c
l
o
a
k
_
s
t
a
t
e
 
=
 
e
n
t
i
t
y
.
c
l
o
a
k
_
s
t
a
t
e
(
)
;
 
 
 
 
l
e
t
 
v
e
t
e
r
a
n
_
r
a
d
a
r
_
i
n
v
i
s
i
b
l
e
 
=
 
o
b
j
e
c
t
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
b
j
e
c
t
|
 
{
 
 
 
 
 
 
 
 
h
a
s
_
w
e
a
p
o
n
_
a
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
v
e
t
e
r
a
n
c
y
(
)
.
r
a
n
k
_
k
i
n
d
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
,
 
 
 
 
 
 
 
 
 
 
 
 
A
b
i
l
i
t
y
:
:
R
a
d
a
r
I
n
v
i
s
i
b
l
e
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
)
;
 
 
 
 
l
e
t
 
v
i
s
i
b
i
l
i
t
y
 
=
 
i
f
 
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
 
 
 
 
 
 
 
 
R
a
d
a
r
R
e
g
i
s
t
r
a
t
i
o
n
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
:
:
B
u
i
l
d
i
n
g
(
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
i
n
v
i
s
i
b
l
e
:
 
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
t
y
p
e
_
i
n
v
i
s
i
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
_
l
i
m
b
o
:
 
e
n
t
i
t
y
.
l
i
f
e
c
y
c
l
e
(
)
.
i
n
_
l
i
m
b
o
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
,
 
 
 
 
 
 
 
 
 
 
 
 
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
a
k
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
_
c
l
o
a
k
_
s
t
a
g
e
:
 
e
n
t
i
t
y
.
b
u
i
l
d
i
n
g
_
c
l
o
a
k
_
s
t
a
g
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
o
g
g
e
d
:
 
!
f
u
l
l
_
v
i
s
i
b
i
l
i
t
y
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
l
o
c
a
l
_
o
w
n
e
r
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
o
c
a
l
|
 
f
o
g
.
i
s
_
o
b
j
e
c
t
_
f
o
g
g
e
d
(
l
o
c
a
l
,
 
e
n
t
i
t
y
.
s
t
a
b
l
e
_
i
d
(
)
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
,
 
 
 
 
 
 
 
 
 
 
 
 
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
,
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
R
a
d
a
r
R
e
g
i
s
t
r
a
t
i
o
n
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
:
:
M
o
b
i
l
e
(
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
i
n
v
i
s
i
b
l
e
:
 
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
t
y
p
e
_
i
n
v
i
s
i
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
n
k
i
n
g
:
 
e
n
t
i
t
y
.
s
i
n
k
i
n
g
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
a
l
i
v
e
:
 
e
n
t
i
t
y
.
l
i
f
e
c
y
c
l
e
(
)
.
o
b
j
e
c
t
_
a
l
i
v
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
_
l
i
m
b
o
:
 
e
n
t
i
t
y
.
l
i
f
e
c
y
c
l
e
(
)
.
i
n
_
l
i
m
b
o
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
,
 
 
 
 
 
 
 
 
 
 
 
 
s
h
r
o
u
d
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
a
k
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
,
 
 
 
 
 
 
 
 
 
 
 
 
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
_
l
e
p
t
o
n
s
:
 
r
a
d
a
r
_
g
e
t
_
h
e
i
g
h
t
_
l
e
p
t
o
n
s
(
e
n
t
i
t
y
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
)
,
 
 
 
 
 
 
 
 
 
 
 
 
v
e
t
e
r
a
n
_
r
a
d
a
r
_
i
n
v
i
s
i
b
l
e
,
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
;
 
 
 
 
R
a
d
a
r
O
b
j
e
c
t
U
p
d
a
t
e
 
{
 
 
 
 
 
 
 
 
s
t
a
b
l
e
_
i
d
:
 
e
n
t
i
t
y
.
s
t
a
b
l
e
_
i
d
(
)
,
 
 
 
 
 
 
 
 
o
w
n
e
r
:
 
e
n
t
i
t
y
.
o
w
n
e
r
(
)
,
 
 
 
 
 
 
 
 
o
r
i
g
i
n
,
 
 
 
 
 
 
 
 
e
v
e
n
t
_
s
o
u
r
c
e
_
c
e
l
l
,
 
 
 
 
 
 
 
 
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
,
 
 
 
 
 
 
 
 
s
e
n
s
o
r
_
a
r
r
a
y
_
w
a
r
n
:
 
o
b
j
e
c
t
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
b
j
e
c
t
|
 
o
b
j
e
c
t
.
s
e
n
s
o
r
_
a
r
r
a
y
_
w
a
r
n
(
)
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
 
 
 
 
 
 
 
 
r
a
d
a
r
_
s
c
a
l
e
:
 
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
c
e
l
l
_
a
x
i
s
_
s
c
a
l
e
(
)
,
 
 
 
 
 
 
 
 
d
i
s
c
o
v
e
r
y
_
o
b
s
e
r
v
e
d
,
 
 
 
 
 
 
 
 
v
i
s
i
b
i
l
i
t
y
,
 
 
 
 
 
 
 
 
/
/
 
A
d
d
O
b
j
e
c
t
T
o
T
r
a
c
k
e
r
 
@
 
0
x
0
0
6
5
5
5
6
0
 
c
o
m
p
a
r
e
s
 
d
i
r
e
c
t
l
y
 
t
o
 
g
_
P
l
a
y
e
r
P
t
r
,
 
 
 
 
 
 
 
 
/
/
 
n
a
r
r
o
w
e
r
 
t
h
a
n
 
I
s
H
u
m
a
n
P
l
a
y
e
r
'
s
 
s
i
n
g
l
e
-
p
l
a
y
e
r
 
s
h
r
o
u
d
 
e
x
c
e
p
t
i
o
n
.
 
 
 
 
 
 
 
 
l
o
c
a
l
_
f
r
o
n
t
:
 
l
o
c
a
l
_
o
w
n
e
r
 
=
=
 
S
o
m
e
(
e
n
t
i
t
y
.
o
w
n
e
r
(
)
)
,
 
 
 
 
 
 
 
 
s
u
r
f
a
c
e
_
e
d
g
e
:
 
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
n
a
t
i
v
e
_
s
u
r
f
a
c
e
.
m
a
p
(
|
s
u
r
f
a
c
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
d
g
e
 
=
 
s
u
p
e
r
:
:
t
r
a
c
k
e
r
:
:
R
a
d
a
r
S
u
r
f
a
c
e
E
d
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
z
e
:
 
s
u
r
f
a
c
e
.
g
e
n
e
r
a
t
e
d
_
s
i
z
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
_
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
o
r
i
g
i
n
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
(
!
e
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
o
r
i
g
i
n
)
 
|
|
 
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
i
s
_
s
o
m
e
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
r
a
d
a
r
_
e
d
g
e
_
c
e
l
l
_
i
n
_
p
l
a
y
f
i
e
l
d
(
f
a
c
t
s
,
 
c
e
l
l
s
,
 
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
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
d
g
e
.
i
n
_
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
o
r
i
g
i
n
 
=
 
S
o
m
e
(
s
u
r
f
a
c
e
.
w
o
r
l
d
_
t
o
_
s
u
r
f
a
c
e
_
p
i
x
e
l
(
r
a
w
_
x
,
 
r
a
w
_
y
,
 
t
r
u
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
e
d
g
e
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
}
}
/
/
/
 
`
0
x
0
0
7
0
D
B
0
A
.
.
0
x
0
0
7
0
D
B
2
1
`
:
 
`
M
a
p
C
l
a
s
s
:
:
I
s
_
C
e
l
l
_
I
n
_
P
l
a
y
f
i
e
l
d
 
@
 
0
x
0
0
5
7
8
5
4
0
`
/
/
/
 
(
m
o
d
e
 
1
)
 
o
n
 
t
h
e
 
o
b
j
e
c
t
'
s
 
G
e
t
C
e
l
l
 
(
v
t
+
0
x
1
C
4
,
/
/
/
 
[
`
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
g
r
o
u
n
d
_
p
o
s
e
:
:
e
n
t
i
t
y
_
n
a
v
i
g
a
t
i
o
n
_
c
e
l
l
_
i
d
e
n
t
i
t
y
`
]
)
.
 
W
i
t
h
o
u
t
/
/
/
 
t
h
e
 
m
a
p
 
t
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
a
y
s
 
o
f
f
 
t
h
e
 
r
a
d
a
r
,
 
a
s
 
i
t
 
d
i
d
 
b
e
f
o
r
e
 
t
h
i
s
 
s
t
e
p
.
f
n
 
r
a
d
a
r
_
e
d
g
e
_
c
e
l
l
_
i
n
_
p
l
a
y
f
i
e
l
d
(
 
 
 
 
f
a
c
t
s
:
 
&
R
a
d
a
r
F
a
c
t
s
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
Q
u
e
r
y
<
'
_
>
>
,
 
 
 
 
b
o
u
n
d
s
:
 
O
p
t
i
o
n
<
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
p
l
a
y
f
i
e
l
d
:
:
P
l
a
y
f
i
e
l
d
B
o
u
n
d
s
>
,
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
 
{
 
 
 
 
 
 
 
 
f
a
c
t
s
.
n
a
v
i
g
a
t
i
o
n
_
c
e
l
l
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
c
e
l
l
_
r
e
c
t
:
:
r
e
t
a
i
n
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
i
n
_
p
l
a
y
f
i
e
l
d
(
c
e
l
l
,
 
b
o
u
n
d
s
,
 
c
e
l
l
s
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
)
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
 
t
e
s
t
s
_
r
e
n
d
e
r
_
a
_
r
)
)
]
m
o
d
 
t
e
s
t
s
 
{
 
 
 
 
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
u
p
e
r
:
:
h
e
l
p
e
r
s
:
:
t
e
s
t
_
r
a
d
a
r
_
s
e
s
s
i
o
n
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
*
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
s
c
e
n
a
r
i
o
_
s
e
s
s
i
o
n
:
:
S
c
e
n
a
r
i
o
G
a
m
e
M
o
d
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
{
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
}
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
s
i
m
:
:
a
m
m
o
:
:
T
e
c
h
n
o
A
m
m
o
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
c
o
m
p
o
n
e
n
t
s
:
:
D
r
i
v
e
C
o
o
r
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
t
u
b
e
_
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
L
o
w
B
r
i
d
g
e
T
u
b
e
M
o
v
e
m
e
n
t
S
t
a
t
e
;
 
 
 
 
f
n
 
m
o
b
i
l
e
(
)
 
-
>
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
i
n
v
i
s
i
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
 
 
 
 
 
 
 
 
 
 
 
 
s
i
n
k
i
n
g
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
a
l
i
v
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
_
l
i
m
b
o
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
h
r
o
u
d
e
d
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
a
k
_
s
t
a
t
e
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
_
l
e
p
t
o
n
s
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
v
e
t
e
r
a
n
_
r
a
d
a
r
_
i
n
v
i
s
i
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
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
f
n
 
b
u
i
l
d
i
n
g
(
)
 
-
>
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
i
n
v
i
s
i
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
 
 
 
 
 
 
 
 
 
 
 
 
i
n
_
l
i
m
b
o
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
a
k
_
s
t
a
t
e
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
_
c
l
o
a
k
_
s
t
a
g
e
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
f
o
g
g
e
d
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
:
 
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
t
e
s
t
]
 
 
 
 
f
n
 
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
_
m
a
p
s
_
n
a
t
i
v
e
_
f
o
o
t
_
s
i
g
n
e
d
_
6
8
4
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
i
t
y
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
1
,
 
"
M
T
N
K
"
,
 
"
S
o
v
i
e
t
"
,
 
4
,
 
5
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
(
&
e
n
t
i
t
y
)
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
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
s
t
a
t
e
 
=
 
S
o
m
e
(
L
o
w
B
r
i
d
g
e
T
u
b
e
M
o
v
e
m
e
n
t
S
t
a
t
e
:
:
f
o
r
_
t
e
s
t
(
 
 
 
 
 
 
 
 
 
 
 
 
T
u
b
e
I
d
(
2
)
,
 
 
 
 
 
 
 
 
 
 
 
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
D
r
i
v
e
C
o
o
r
d
 
{
 
x
:
 
0
,
 
y
:
 
0
,
 
z
:
 
0
 
}
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
(
&
e
n
t
i
t
y
)
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
s
e
t
_
c
a
t
e
g
o
r
y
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
E
n
t
i
t
y
C
a
t
e
g
o
r
y
:
:
A
i
r
c
r
a
f
t
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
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
s
t
a
t
e
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
i
n
s
t
a
l
l
_
a
m
m
o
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
S
o
m
e
(
T
e
c
h
n
o
A
m
m
o
:
:
n
e
w
(
3
)
)
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
(
&
e
n
t
i
t
y
)
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
i
n
s
t
a
l
l
_
a
m
m
o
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
N
o
n
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
(
&
e
n
t
i
t
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
A
m
m
o
=
-
1
 
k
e
e
p
s
 
t
h
e
 
s
i
g
n
e
d
 
b
y
t
e
 
n
e
g
a
t
i
v
e
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
s
e
t
_
c
a
t
e
g
o
r
y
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
E
n
t
i
t
y
C
a
t
e
g
o
r
y
:
:
S
t
r
u
c
t
u
r
e
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
i
n
s
t
a
l
l
_
a
m
m
o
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
S
o
m
e
(
T
e
c
h
n
o
A
m
m
o
:
:
n
e
w
(
3
)
)
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
(
&
e
n
t
i
t
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
B
u
i
l
d
i
n
g
 
l
a
c
k
s
 
A
b
s
t
r
a
c
t
F
l
a
g
s
 
I
s
F
o
o
t
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
e
n
e
m
y
_
s
e
n
s
e
d
_
s
o
u
r
c
e
_
u
s
e
s
_
r
a
w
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
a
n
c
h
o
r
_
n
o
t
_
v
i
s
i
b
i
l
i
t
y
_
c
e
n
t
e
r
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
i
t
y
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
1
,
 
"
B
L
D
G
"
,
 
"
E
n
e
m
y
"
,
 
4
,
 
5
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
s
e
t
_
c
a
t
e
g
o
r
y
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
E
n
t
i
t
y
C
a
t
e
g
o
r
y
:
:
S
t
r
u
c
t
u
r
e
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
l
d
o
m
 
 
 
 
 
 
 
 
 
 
 
 
.
t
y
p
e
_
f
a
c
t
s
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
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
"
3
x
2
"
.
t
o
_
s
t
r
i
n
g
(
)
.
i
n
t
o
(
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
a
w
 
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
g
r
o
u
n
d
_
p
o
s
e
:
:
p
o
s
i
t
i
o
n
_
w
o
r
l
d
_
x
y
(
&
e
n
t
i
t
y
.
p
o
s
i
t
i
o
n
)
;
 
 
 
 
 
 
 
 
l
e
t
 
v
i
s
i
b
i
l
i
t
y
 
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
g
r
o
u
n
d
_
p
o
s
e
:
:
o
b
j
e
c
t
_
c
e
n
t
e
r
_
x
y
(
&
e
n
t
i
t
y
)
;
 
 
 
 
 
 
 
 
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
r
a
d
a
r
_
f
o
g
_
c
e
l
l
_
f
r
o
m
_
l
e
p
t
o
n
s
(
r
a
w
[
0
]
,
 
r
a
w
[
1
]
)
,
 
S
o
m
e
(
(
4
,
 
5
)
)
)
;
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
f
o
g
_
c
e
l
l
_
f
r
o
m
_
l
e
p
t
o
n
s
(
v
i
s
i
b
i
l
i
t
y
[
0
]
,
 
v
i
s
i
b
i
l
i
t
y
[
1
]
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
(
4
,
 
5
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
B
u
i
l
d
i
n
g
C
l
a
s
s
 
+
0
x
3
2
4
 
m
a
y
 
c
e
n
t
e
r
 
i
t
s
 
q
u
e
r
y
,
 
b
u
t
 
0
x
7
0
D
A
D
7
 
p
a
c
k
s
 
O
b
j
e
c
t
+
0
x
9
C
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
o
b
j
e
c
t
_
u
p
d
a
t
e
_
u
s
e
s
_
n
a
t
i
v
e
_
w
o
r
l
d
_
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
_
s
h
a
r
e
d
_
w
i
t
h
_
c
e
l
l
_
e
v
e
n
t
s
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
u
r
f
a
c
e
 
=
 
c
r
a
t
e
:
:
r
e
n
d
e
r
:
:
r
a
d
a
r
:
:
g
e
o
m
e
t
r
y
:
:
N
a
t
i
v
e
R
a
d
a
r
S
u
r
f
a
c
e
G
e
o
m
e
t
r
y
:
:
f
r
o
m
_
r
a
w
_
r
e
c
t
(
 
 
 
 
 
 
 
 
 
 
 
 
0
,
 
0
,
 
3
0
0
,
 
1
8
0
,
 
 
 
 
 
 
 
 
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
w
i
d
e
 
g
e
n
e
r
a
t
e
d
 
s
u
r
f
a
c
e
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
i
t
y
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
1
,
 
"
M
T
N
K
"
,
 
"
E
n
e
m
y
"
,
 
1
2
0
,
 
3
0
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
 
 
 
 
 
 
 
 
 
 
 
 
.
p
o
s
i
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
_
s
u
b
_
x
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
f
i
x
e
d
_
m
a
t
h
:
:
S
i
m
F
i
x
e
d
:
:
f
r
o
m
_
n
u
m
(
0
)
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
 
 
 
 
 
 
 
 
 
 
 
 
.
p
o
s
i
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
_
s
u
b
_
y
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
f
i
x
e
d
_
m
a
t
h
:
:
S
i
m
F
i
x
e
d
:
:
f
r
o
m
_
n
u
m
(
0
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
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
i
o
n
 
=
 
v
i
s
i
b
i
l
i
t
y
_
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
(
)
;
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
s
u
r
f
a
c
e
 
=
 
S
o
m
e
(
s
u
r
f
a
c
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
u
p
d
a
t
e
 
=
 
b
u
i
l
d
_
r
a
d
a
r
_
o
b
j
e
c
t
_
u
p
d
a
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
&
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
O
b
j
e
c
t
R
e
c
o
r
d
:
:
o
f
_
t
e
s
t
(
&
e
n
t
i
t
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
F
o
g
S
t
a
t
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
,
 
 
 
 
 
 
 
 
 
 
 
 
&
D
e
f
a
u
l
t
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
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
C
o
n
t
r
o
l
P
r
o
j
e
c
t
i
o
n
:
:
f
o
r
_
n
a
t
i
v
e
_
v
i
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
t
e
s
t
_
r
a
d
a
r
_
s
e
s
s
i
o
n
(
S
c
e
n
a
r
i
o
G
a
m
e
M
o
d
e
:
:
C
a
m
p
a
i
g
n
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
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
h
o
u
s
e
s
:
:
H
o
u
s
e
s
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
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
o
c
a
l
 
=
 
s
u
r
f
a
c
e
.
c
e
l
l
_
t
o
_
s
u
r
f
a
c
e
_
p
i
x
e
l
(
(
1
2
0
,
 
3
0
)
)
;
 
 
 
 
 
 
 
 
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
u
p
d
a
t
e
.
o
r
i
g
i
n
,
 
l
o
c
a
l
,
 
"
T
e
c
h
n
o
+
0
x
4
A
0
 
u
s
e
s
 
F
U
N
_
0
0
6
5
5
7
F
0
"
)
;
 
 
 
 
 
 
 
 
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
u
p
d
a
t
e
.
e
v
e
n
t
_
s
o
u
r
c
e
_
c
e
l
l
,
 
S
o
m
e
(
(
1
2
0
,
 
3
0
)
)
)
;
 
 
 
 
 
 
 
 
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
u
r
f
a
c
e
.
s
u
r
f
a
c
e
_
t
o
_
a
p
e
r
t
u
r
e
_
p
i
x
e
l
(
u
p
d
a
t
e
.
o
r
i
g
i
n
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
u
r
f
a
c
e
.
s
u
r
f
a
c
e
_
t
o
_
a
p
e
r
t
u
r
e
_
p
i
x
e
l
(
l
o
c
a
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
o
b
j
e
c
t
 
a
n
d
 
t
y
p
e
-
5
 
s
o
u
r
c
e
 
r
e
c
e
i
v
e
 
o
n
e
 
i
d
e
n
t
i
c
a
l
 
f
i
n
a
l
 
c
o
p
y
 
t
r
a
n
s
f
o
r
m
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
s
i
n
k
i
n
g
_
o
w
n
e
r
_
c
l
e
a
r
s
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
r
a
d
a
r
_
r
e
g
i
s
t
r
a
t
i
o
n
_
b
e
f
o
r
e
_
h
u
l
l
_
c
l
e
a
n
u
p
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
R
u
l
e
S
e
t
:
:
f
r
o
m
_
i
n
i
(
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
i
n
i
_
p
a
r
s
e
r
:
:
I
n
i
F
i
l
e
:
:
f
r
o
m
_
s
t
r
(
 
 
 
 
 
 
 
 
 
 
 
 
"
[
V
e
h
i
c
l
e
T
y
p
e
s
]
\
n
0
=
T
E
S
T
\
n
[
T
E
S
T
]
\
n
N
a
v
a
l
=
y
e
s
\
n
S
t
r
e
n
g
t
h
=
8
0
0
\
n
"
,
 
 
 
 
 
 
 
 
)
)
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
i
m
 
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
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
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
 
i
d
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
_
m
u
t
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
)
.
a
l
l
o
c
a
t
e
_
s
t
a
b
l
e
_
i
d
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
i
t
y
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
i
d
,
 
"
T
E
S
T
"
,
 
"
A
m
e
r
i
c
a
n
s
"
,
 
4
,
 
5
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
s
e
t
_
t
y
p
e
_
r
e
f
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
s
i
m
.
i
n
t
e
r
n
(
"
T
E
S
T
"
)
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
s
e
t
_
o
w
n
e
r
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
s
i
m
.
i
n
t
e
r
n
(
"
A
m
e
r
i
c
a
n
s
"
)
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
s
e
t
_
c
a
t
e
g
o
r
y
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
E
n
t
i
t
y
C
a
t
e
g
o
r
y
:
:
U
n
i
t
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
l
i
f
e
c
y
c
l
e
.
s
e
t
_
i
n
_
l
i
m
b
o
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
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
s
i
m
.
e
n
t
i
t
i
e
s
_
m
u
t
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
)
.
i
n
s
e
r
t
(
e
n
t
i
t
y
)
;
 
 
 
 
 
 
 
 
l
e
t
 
u
p
d
a
t
e
 
=
 
|
s
i
m
:
 
&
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
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
r
a
d
a
r
_
o
b
j
e
c
t
_
u
p
d
a
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
P
r
e
s
e
n
t
a
t
i
o
n
F
r
a
m
e
:
:
o
f
_
t
e
s
t
(
s
i
m
,
 
&
r
u
l
e
s
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
(
i
d
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
f
o
g
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
h
o
u
s
e
_
a
l
l
i
a
n
c
e
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
c
o
n
t
r
o
l
_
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
s
i
m
.
i
n
t
e
r
n
e
r
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
b
i
l
i
t
y
_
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
t
r
a
c
k
e
r
 
=
 
s
u
p
e
r
:
:
s
u
p
e
r
:
:
t
r
a
c
k
e
r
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
R
a
d
a
r
T
r
a
c
k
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
;
 
 
 
 
 
 
 
 
t
r
a
c
k
e
r
.
u
p
d
a
t
e
_
o
b
j
e
c
t
(
u
p
d
a
t
e
(
&
s
i
m
)
,
 
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
t
r
a
c
k
e
r
.
i
s
_
r
e
g
i
s
t
e
r
e
d
(
i
d
)
)
;
 
 
 
 
 
 
 
 
s
i
m
.
b
e
g
i
n
_
s
h
i
p
_
s
i
n
k
i
n
g
(
i
d
,
 
&
r
u
l
e
s
,
 
&
m
u
t
 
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
w
o
r
l
d
:
:
F
r
a
m
e
E
f
f
e
c
t
s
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
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
s
i
m
.
e
n
t
i
t
i
e
s
(
)
.
g
e
t
(
i
d
)
.
u
n
w
r
a
p
(
)
.
l
i
f
e
c
y
c
l
e
.
o
b
j
e
c
t
_
a
l
i
v
e
(
)
)
;
 
 
 
 
 
 
 
 
t
r
a
c
k
e
r
.
u
p
d
a
t
e
_
o
b
j
e
c
t
(
u
p
d
a
t
e
(
&
s
i
m
)
,
 
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
!
t
r
a
c
k
e
r
.
i
s
_
r
e
g
i
s
t
e
r
e
d
(
i
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
T
e
c
h
n
o
7
0
D
1
D
0
 
r
e
a
d
s
 
+
3
C
D
 
b
e
f
o
r
e
 
d
i
s
c
o
v
e
r
y
/
o
w
n
e
r
 
g
a
t
e
s
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
f
n
 
f
l
a
t
_
c
e
l
l
(
r
x
:
 
u
1
6
,
 
r
y
:
 
u
1
6
)
 
-
>
 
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
 
{
 
 
 
 
 
 
 
 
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
p
e
e
d
_
c
o
s
t
s
:
 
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
T
E
S
T
_
O
P
E
N
_
S
P
E
E
D
_
C
O
S
T
S
,
 
 
 
 
 
 
 
 
 
 
 
 
b
a
s
e
_
s
p
e
e
d
_
c
o
s
t
s
:
 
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
T
E
S
T
_
O
P
E
N
_
S
P
E
E
D
_
C
O
S
T
S
,
 
 
 
 
 
 
 
 
 
 
 
 
.
.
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
t
e
s
t
_
s
m
u
d
g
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
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
f
l
a
t
_
t
e
r
r
a
i
n
(
s
i
d
e
:
 
u
1
6
)
 
-
>
 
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
 
{
 
 
 
 
 
 
 
 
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
t
e
s
t
_
g
r
i
d
(
s
i
d
e
,
 
s
i
d
e
,
 
f
l
a
t
_
c
e
l
l
)
 
 
 
 
}
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
v
i
s
i
b
i
l
i
t
y
_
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
(
)
 
-
>
 
R
a
d
a
r
P
r
o
j
e
c
t
i
o
n
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
R
a
d
a
r
P
r
o
j
e
c
t
i
o
n
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
n
a
t
i
v
e
_
s
u
r
f
a
c
e
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
o
r
i
g
i
n
_
x
:
 
0
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
o
r
i
g
i
n
_
y
:
 
0
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
w
i
d
t
h
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
h
e
i
g
h
t
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
m
a
p
_
o
f
f
s
e
t
_
x
:
 
0
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
m
a
p
_
o
f
f
s
e
t
_
y
:
 
0
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
m
a
p
_
p
i
x
e
l
_
w
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
m
a
p
_
p
i
x
e
l
_
h
:
 
1
.
0
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
_
m
o
b
i
l
e
_
c
t
o
r
_
g
a
t
e
s
_
p
r
e
c
e
d
e
_
h
u
m
a
n
_
d
i
s
c
o
v
e
r
y
(
)
 
{
 
 
 
 
 
 
 
 
f
o
r
 
f
a
c
t
s
 
i
n
 
[
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
i
n
v
i
s
i
b
l
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
n
k
i
n
g
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
_
a
l
i
v
e
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
_
l
i
m
b
o
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
]
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
f
a
c
t
s
,
 
t
r
u
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
H
I
D
D
E
N
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
_
h
u
m
a
n
_
o
w
n
e
r
_
r
e
t
u
r
n
s
_
c
a
c
h
e
d
_
d
i
s
c
o
v
e
r
y
_
b
e
f
o
r
e
_
f
r
e
s
h
_
q
u
e
r
i
e
s
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
f
a
c
t
s
 
=
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
h
r
o
u
d
e
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
a
k
_
s
t
a
t
e
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
f
a
c
t
s
,
 
f
a
l
s
e
)
.
v
i
s
i
b
l
e
)
;
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
f
a
c
t
s
,
 
t
r
u
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
V
I
S
I
B
L
E
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
_
m
o
b
i
l
e
_
c
l
o
a
k
_
s
e
n
s
o
r
_
a
l
l
i
a
n
c
e
_
a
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
m
a
t
c
h
_
o
u
t
c
o
d
e
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
c
l
o
a
k
e
d
 
=
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
a
k
_
s
t
a
t
e
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
c
l
o
a
k
e
d
,
 
f
a
l
s
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
H
I
D
D
E
N
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
c
l
o
a
k
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
b
l
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
_
c
o
d
e
:
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
c
l
o
a
k
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
u
t
_
c
o
d
e
,
 
 
 
 
 
 
 
 
 
 
 
 
0
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
_
l
e
p
t
o
n
s
:
 
-
2
1
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
u
t
_
c
o
d
e
,
 
 
 
 
 
 
 
 
 
 
 
 
2
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
_
l
e
p
t
o
n
s
:
 
-
2
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
v
i
s
i
b
l
e
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
_
a
i
_
s
h
r
o
u
d
_
a
n
d
_
v
e
t
e
r
a
n
_
r
a
d
a
r
_
i
n
v
i
s
i
b
l
e
_
r
e
q
u
i
r
e
_
s
e
n
s
o
r
(
)
 
{
 
 
 
 
 
 
 
 
f
o
r
 
f
a
c
t
s
 
i
n
 
[
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
h
r
o
u
d
e
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
e
t
e
r
a
n
_
r
a
d
a
r
_
i
n
v
i
s
i
b
l
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
]
 
{
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
f
a
c
t
s
,
 
f
a
l
s
e
)
.
v
i
s
i
b
l
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
n
s
e
d
 
=
 
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
f
a
c
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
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
n
s
e
d
.
v
i
s
i
b
l
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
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
n
s
e
d
.
o
u
t
_
c
o
d
e
,
 
0
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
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
t
w
o
_
c
o
r
n
e
r
_
a
n
d
_
c
l
o
a
k
_
c
o
n
t
r
a
c
t
_
i
s
_
d
i
s
t
i
n
c
t
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
b
o
t
h
_
s
h
r
o
u
d
e
d
 
=
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
.
.
b
u
i
l
d
i
n
g
(
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
b
o
t
h
_
s
h
r
o
u
d
e
d
,
 
f
a
l
s
e
)
.
v
i
s
i
b
l
e
)
;
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
b
o
t
h
_
s
h
r
o
u
d
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
V
i
s
i
b
i
l
i
t
y
R
e
s
u
l
t
:
:
V
I
S
I
B
L
E
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
l
o
a
k
_
s
t
a
t
e
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
s
e
n
s
o
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
b
u
i
l
d
i
n
g
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
u
t
_
c
o
d
e
,
 
 
 
 
 
 
 
 
 
 
 
 
1
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
v
i
s
i
b
l
e
 
f
a
r
 
c
o
r
n
e
r
 
a
d
m
i
t
s
 
t
h
e
 
b
u
i
l
d
i
n
g
,
 
w
h
i
l
e
 
a
 
m
o
b
i
l
e
 
i
n
 
s
h
r
o
u
d
 
 
 
 
 
 
 
 
/
/
 
a
t
 
t
h
a
t
 
s
a
m
e
 
o
r
i
g
i
n
 
s
t
i
l
l
 
r
e
q
u
i
r
e
s
 
a
 
s
e
n
s
o
r
.
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
b
u
i
l
d
i
n
g
(
)
,
 
f
a
l
s
e
)
.
v
i
s
i
b
l
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
!
r
a
d
a
r
_
m
o
b
i
l
e
_
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
M
o
b
i
l
e
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
h
r
o
u
d
e
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
o
b
i
l
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
v
i
s
i
b
l
e
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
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
h
u
m
a
n
_
a
n
d
_
t
y
p
e
_
l
i
f
e
c
y
c
l
e
_
o
r
d
e
r
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
h
u
m
a
n
 
=
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
_
i
s
_
h
u
m
a
n
_
p
l
a
y
e
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
e
s
h
_
i
n
_
p
l
a
y
f
i
e
l
d
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
.
.
b
u
i
l
d
i
n
g
(
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
h
u
m
a
n
,
 
t
r
u
e
)
.
v
i
s
i
b
l
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
h
u
m
a
n
,
 
f
a
l
s
e
)
.
v
i
s
i
b
l
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
!
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
i
n
v
i
s
i
b
l
e
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
h
u
m
a
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
v
i
s
i
b
l
e
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
!
r
a
d
a
r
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
r
e
g
i
s
t
r
a
t
i
o
n
_
v
i
s
i
b
i
l
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
B
u
i
l
d
i
n
g
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
_
l
i
m
b
o
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
h
u
m
a
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
v
i
s
i
b
l
e
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
_
f
r
e
s
h
_
m
o
d
e
_
o
n
e
_
i
g
n
o
r
e
s
_
s
t
a
l
e
_
s
t
o
r
e
d
_
m
e
m
b
e
r
s
h
i
p
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
b
o
u
n
d
s
 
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
p
l
a
y
f
i
e
l
d
:
:
P
l
a
y
f
i
e
l
d
B
o
u
n
d
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
a
s
e
:
 
1
6
,
 
 
 
 
 
 
 
 
 
 
 
 
o
f
f
_
f
c
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
o
f
f
_
1
0
0
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
o
f
f
_
1
0
4
:
 
1
2
,
 
 
 
 
 
 
 
 
 
 
 
 
o
f
f
_
1
0
8
:
 
8
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
t
e
r
r
a
i
n
 
=
 
f
l
a
t
_
t
e
r
r
a
i
n
(
3
2
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
i
t
y
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
1
,
 
"
D
O
T
"
,
 
"
E
n
e
m
y
"
,
 
1
2
,
 
1
0
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
s
e
t
_
i
n
_
p
l
a
y
f
i
e
l
d
(
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
r
a
d
a
r
_
f
r
e
s
h
_
m
o
d
e
_
o
n
e
_
m
e
m
b
e
r
s
h
i
p
(
 
 
 
 
 
 
 
 
 
 
 
 
&
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
O
b
j
e
c
t
R
e
c
o
r
d
:
:
o
f
_
t
e
s
t
(
&
e
n
t
i
t
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
b
o
u
n
d
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
t
e
r
r
a
i
n
)
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
s
e
t
_
i
n
_
p
l
a
y
f
i
e
l
d
(
t
r
u
e
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
p
o
s
i
t
i
o
n
.
s
e
t
_
r
x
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
2
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
p
o
s
i
t
i
o
n
.
s
e
t
_
r
y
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
2
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
r
a
d
a
r
_
f
r
e
s
h
_
m
o
d
e
_
o
n
e
_
m
e
m
b
e
r
s
h
i
p
(
 
 
 
 
 
 
 
 
 
 
 
 
&
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
O
b
j
e
c
t
R
e
c
o
r
d
:
:
o
f
_
t
e
s
t
(
&
e
n
t
i
t
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
b
o
u
n
d
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
t
e
r
r
a
i
n
)
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
r
a
d
a
r
_
f
r
e
s
h
_
m
o
d
e
_
o
n
e
_
m
e
m
b
e
r
s
h
i
p
(
 
 
 
 
 
 
 
 
 
 
 
 
&
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
O
b
j
e
c
t
R
e
c
o
r
d
:
:
o
f
_
t
e
s
t
(
&
e
n
t
i
t
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
b
o
u
n
d
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
u
n
i
t
 
c
e
n
t
r
e
d
 
o
n
 
t
h
e
 
p
l
a
y
f
i
e
l
d
'
s
 
b
o
t
t
o
m
 
r
o
w
 
p
r
o
j
e
c
t
s
 
o
n
e
 
p
i
x
e
l
 
p
a
s
t
 
 
 
 
/
/
/
 
t
h
e
 
g
e
n
e
r
a
t
e
d
 
s
u
r
f
a
c
e
 
(
`
0
x
0
0
6
5
5
7
F
0
`
,
 
c
l
a
m
p
 
0
)
.
 
T
e
c
h
n
o
C
l
a
s
s
+
0
x
4
A
0
 
 
 
 
/
/
/
 
r
e
-
p
r
o
j
e
c
t
s
 
i
t
 
w
i
t
h
 
c
l
a
m
p
i
n
g
 
w
h
i
l
e
 
i
t
s
 
c
e
l
l
 
i
s
 
i
n
 
t
h
e
 
p
l
a
y
f
i
e
l
d
 
 
 
 
/
/
/
 
(
`
0
x
0
0
7
0
D
A
D
C
.
.
0
x
0
0
7
0
D
B
6
4
`
)
,
 
s
o
 
i
t
s
 
d
o
t
 
s
i
t
s
 
o
n
 
t
h
e
 
s
u
r
f
a
c
e
 
e
d
g
e
.
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
a
_
u
n
i
t
_
o
n
_
t
h
e
_
b
o
t
t
o
m
_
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
r
o
w
_
k
e
e
p
s
_
i
t
s
_
r
a
d
a
r
_
d
o
t
_
o
n
_
t
h
e
_
e
d
g
e
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
b
o
u
n
d
s
 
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
p
l
a
y
f
i
e
l
d
:
:
P
l
a
y
f
i
e
l
d
B
o
u
n
d
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
a
s
e
:
 
1
6
,
 
 
 
 
 
 
 
 
 
 
 
 
o
f
f
_
f
c
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
o
f
f
_
1
0
0
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
o
f
f
_
1
0
4
:
 
1
2
,
 
 
 
 
 
 
 
 
 
 
 
 
o
f
f
_
1
0
8
:
 
8
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
t
e
r
r
a
i
n
 
=
 
f
l
a
t
_
t
e
r
r
a
i
n
(
3
2
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
e
l
l
s
 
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
Q
u
e
r
y
:
:
i
s
o
l
a
t
e
d
(
&
t
e
r
r
a
i
n
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
u
r
f
a
c
e
 
=
 
c
r
a
t
e
:
:
r
e
n
d
e
r
:
:
r
a
d
a
r
:
:
g
e
o
m
e
t
r
y
:
:
N
a
t
i
v
e
R
a
d
a
r
S
u
r
f
a
c
e
G
e
o
m
e
t
r
y
:
:
f
r
o
m
_
p
l
a
y
f
i
e
l
d
(
 
 
 
 
 
 
 
 
 
 
 
 
&
t
e
r
r
a
i
n
,
 
b
o
u
n
d
s
,
 
 
 
 
 
 
 
 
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
l
a
t
 
p
l
a
y
f
i
e
l
d
 
s
u
r
f
a
c
e
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
r
x
,
 
r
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
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
c
e
l
l
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
o
u
n
d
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
_
h
e
i
g
h
t
_
a
w
a
r
e
_
p
a
c
k
e
d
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
r
x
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
l
e
v
e
l
 
a
s
 
i
8
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
x
_
b
y
_
k
e
y
(
|
&
(
r
x
,
 
r
y
)
|
 
(
r
x
 
+
 
r
y
,
 
r
x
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
a
 
p
l
a
y
f
i
e
l
d
 
c
e
l
l
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
i
t
y
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
1
,
 
"
M
T
N
K
"
,
 
"
E
n
e
m
y
"
,
 
r
x
,
 
r
y
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
l
i
f
e
c
y
c
l
e
.
s
e
t
_
i
n
_
l
i
m
b
o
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
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
l
o
c
o
m
o
t
o
r
 
=
 
S
o
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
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
L
o
c
o
m
o
t
o
r
S
t
a
t
e
:
:
f
o
r
_
t
e
s
t
_
k
i
n
d
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
l
o
c
o
m
o
t
o
r
_
t
y
p
e
:
:
L
o
c
o
m
o
t
o
r
K
i
n
d
:
:
D
r
i
v
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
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
i
o
n
 
=
 
v
i
s
i
b
i
l
i
t
y
_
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
(
)
;
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
s
u
r
f
a
c
e
 
=
 
S
o
m
e
(
s
u
r
f
a
c
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
u
p
d
a
t
e
 
=
 
b
u
i
l
d
_
r
a
d
a
r
_
o
b
j
e
c
t
_
u
p
d
a
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
&
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
O
b
j
e
c
t
R
e
c
o
r
d
:
:
o
f
_
t
e
s
t
_
i
n
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
e
n
t
i
t
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
t
e
r
r
a
i
n
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
r
u
l
e
s
e
t
:
:
R
u
l
e
S
e
t
:
:
e
m
p
t
y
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
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
F
o
g
S
t
a
t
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
,
 
 
 
 
 
 
 
 
 
 
 
 
&
D
e
f
a
u
l
t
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
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
C
o
n
t
r
o
l
P
r
o
j
e
c
t
i
o
n
:
:
f
o
r
_
n
a
t
i
v
e
_
v
i
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
t
e
s
t
_
r
a
d
a
r
_
s
e
s
s
i
o
n
(
S
c
e
n
a
r
i
o
G
a
m
e
M
o
d
e
:
:
C
a
m
p
a
i
g
n
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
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
h
o
u
s
e
s
:
:
H
o
u
s
e
s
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
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
b
o
u
n
d
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
c
e
l
l
s
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
s
u
r
f
a
c
e
.
g
e
n
e
r
a
t
e
d
_
s
i
z
e
(
)
;
 
 
 
 
 
 
 
 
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
u
p
d
a
t
e
.
o
r
i
g
i
n
.
1
,
 
h
e
i
g
h
t
,
 
"
o
n
e
 
p
i
x
e
l
 
p
a
s
t
 
t
h
e
 
s
u
r
f
a
c
e
"
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
(
0
.
.
w
i
d
t
h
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
u
p
d
a
t
e
.
o
r
i
g
i
n
.
0
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
t
r
a
c
k
e
r
 
=
 
s
u
p
e
r
:
:
s
u
p
e
r
:
:
t
r
a
c
k
e
r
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
R
a
d
a
r
T
r
a
c
k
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
;
 
 
 
 
 
 
 
 
t
r
a
c
k
e
r
.
u
p
d
a
t
e
_
o
b
j
e
c
t
(
u
p
d
a
t
e
,
 
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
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
t
r
a
c
k
e
r
.
e
n
t
r
i
e
s
_
a
t
(
u
p
d
a
t
e
.
o
r
i
g
i
n
.
0
,
 
h
e
i
g
h
t
 
-
 
1
)
,
 
v
e
c
!
[
1
]
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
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
s
h
r
o
u
d
_
s
a
m
p
l
e
s
_
o
r
i
g
i
n
_
a
n
d
_
f
a
r
_
c
o
r
n
e
r
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
o
c
a
l
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
(
"
L
o
c
a
l
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
i
t
y
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
1
,
 
"
B
L
D
G
"
,
 
"
E
n
e
m
y
"
,
 
4
,
 
4
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
l
d
o
m
 
 
 
 
 
 
 
 
 
 
 
 
.
t
y
p
e
_
f
a
c
t
s
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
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
"
3
x
2
"
.
t
o
_
s
t
r
i
n
g
(
)
.
i
n
t
o
(
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
o
c
a
t
i
o
n
 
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
g
r
o
u
n
d
_
p
o
s
e
:
:
o
b
j
e
c
t
_
l
o
c
a
t
i
o
n
(
&
e
n
t
i
t
y
,
 
N
o
n
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
f
o
g
 
=
 
F
o
g
S
t
a
t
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
;
 
 
 
 
 
 
 
 
f
o
g
.
m
a
r
k
_
v
i
s
i
b
l
e
_
f
o
r
_
o
w
n
e
r
(
l
o
c
a
l
,
 
6
,
 
5
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
r
a
d
a
r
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
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
(
 
 
 
 
 
 
 
 
 
 
 
 
&
f
o
g
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
l
o
c
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
l
o
c
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
(
3
,
 
2
)
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
o
g
 
=
 
F
o
g
S
t
a
t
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
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
r
a
d
a
r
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
b
o
t
h
_
c
o
r
n
e
r
s
_
s
h
r
o
u
d
e
d
(
 
 
 
 
 
 
 
 
 
 
 
 
&
f
o
g
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
l
o
c
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
l
o
c
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
(
3
,
 
2
)
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
`
0
x
0
0
4
5
7
1
7
0
`
:
 
a
n
 
A
I
 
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
e
 
l
o
c
a
l
 
p
l
a
y
e
r
 
s
e
e
s
 
o
n
l
y
 
a
s
 
a
 
f
o
g
g
e
d
 
 
 
 
/
/
/
 
i
m
a
g
e
 
(
+
0
x
6
E
7
,
 
s
e
t
 
b
y
 
t
h
e
 
f
o
g
g
e
d
-
o
b
j
e
c
t
 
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
 
`
0
x
0
0
4
D
1
0
D
5
`
)
 
 
 
 
/
/
/
 
n
e
e
d
s
 
a
 
s
e
n
s
o
r
 
t
o
 
r
e
g
i
s
t
e
r
 
o
n
 
t
h
e
 
r
a
d
a
r
,
 
l
i
k
e
 
a
 
s
h
r
o
u
d
e
d
 
o
n
e
.
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
_
a
_
f
o
g
g
e
d
_
a
i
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
n
e
e
d
s
_
a
_
s
e
n
s
o
r
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
o
c
a
l
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
(
"
L
o
c
a
l
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
b
u
i
l
d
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
2
,
 
"
B
L
D
G
"
,
 
"
E
n
e
m
y
"
,
 
1
0
,
 
1
0
)
;
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
s
e
t
_
c
a
t
e
g
o
r
y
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
E
n
t
i
t
y
C
a
t
e
g
o
r
y
:
:
S
t
r
u
c
t
u
r
e
)
;
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
l
d
o
m
 
 
 
 
 
 
 
 
 
 
 
 
.
t
y
p
e
_
f
a
c
t
s
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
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
"
2
x
2
"
.
t
o
_
s
t
r
i
n
g
(
)
.
i
n
t
o
(
)
)
;
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
l
i
f
e
c
y
c
l
e
.
s
e
t
_
i
n
_
l
i
m
b
o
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
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
f
o
g
 
=
 
F
o
g
S
t
a
t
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
;
 
 
 
 
 
 
 
 
f
o
g
.
m
a
r
k
_
v
i
s
i
b
l
e
_
f
o
r
_
o
w
n
e
r
(
l
o
c
a
l
,
 
1
0
,
 
1
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
v
i
s
i
b
l
e
 
=
 
|
f
o
g
:
 
&
F
o
g
S
t
a
t
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
r
a
d
a
r
_
o
b
j
e
c
t
_
u
p
d
a
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
O
b
j
e
c
t
R
e
c
o
r
d
:
:
o
f
_
t
e
s
t
(
&
b
u
i
l
d
i
n
g
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
l
o
c
a
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
o
g
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
D
e
f
a
u
l
t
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
C
o
n
t
r
o
l
P
r
o
j
e
c
t
i
o
n
:
:
f
o
r
_
n
a
t
i
v
e
_
v
i
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
t
e
s
t
_
r
a
d
a
r
_
s
e
s
s
i
o
n
(
S
c
e
n
a
r
i
o
G
a
m
e
M
o
d
e
:
:
S
k
i
r
m
i
s
h
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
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
h
o
u
s
e
s
:
:
H
o
u
s
e
s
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
b
i
l
i
t
y
_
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
v
i
s
i
b
i
l
i
t
y
 
 
 
 
 
 
 
 
 
 
 
 
.
e
v
a
l
u
a
t
e
(
f
a
l
s
e
)
 
 
 
 
 
 
 
 
 
 
 
 
.
v
i
s
i
b
l
e
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
v
i
s
i
b
l
e
(
&
f
o
g
)
)
;
 
 
 
 
 
 
 
 
f
o
g
.
s
e
t
_
o
b
j
e
c
t
_
f
o
g
g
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
l
o
c
a
l
,
 
2
,
 
t
r
u
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
v
i
s
i
b
l
e
(
&
f
o
g
)
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
`
0
x
0
0
7
0
D
3
0
E
.
.
0
x
0
0
7
0
D
3
4
B
`
 
a
n
d
 
`
0
x
0
0
4
5
7
1
1
7
.
.
0
x
0
0
4
5
7
1
4
B
`
 
a
s
k
 
 
 
 
/
/
/
 
`
M
a
p
C
l
a
s
s
:
:
I
s
S
h
r
o
u
d
e
d
 
@
 
0
x
0
0
5
8
6
3
6
0
`
 
a
t
 
t
h
e
 
L
o
c
a
t
i
o
n
,
 
w
h
i
c
h
 
r
a
i
s
e
s
 
t
h
e
 
 
 
 
/
/
/
 
p
o
i
n
t
 
b
y
 
i
t
s
 
h
e
i
g
h
t
.
 
O
n
 
l
e
v
e
l
-
4
 
g
r
o
u
n
d
 
a
n
 
e
n
e
m
y
 
a
t
 
(
1
0
,
 
1
0
)
 
i
s
 
t
e
s
t
e
d
 
 
 
 
/
/
/
 
a
t
 
(
8
,
 
8
)
,
 
a
n
d
 
a
 
2
x
2
 
b
u
i
l
d
i
n
g
'
s
 
f
a
r
 
c
o
r
n
e
r
 
(
1
1
,
 
1
1
)
 
a
t
 
(
9
,
 
9
)
.
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
s
h
r
o
u
d
_
i
s
_
t
e
s
t
e
d
_
a
t
_
t
h
e
_
h
e
i
g
h
t
_
r
a
i
s
e
d
_
l
o
c
a
t
i
o
n
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
o
c
a
l
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
(
"
L
o
c
a
l
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
t
e
r
r
a
i
n
 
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
t
e
s
t
_
g
r
i
d
(
3
2
,
 
3
2
,
 
|
r
x
,
 
r
y
|
 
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
v
e
l
:
 
4
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
f
l
a
t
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
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
e
l
l
s
 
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
Q
u
e
r
y
:
:
i
s
o
l
a
t
e
d
(
&
t
e
r
r
a
i
n
)
;
 
 
 
 
 
 
 
 
l
e
t
 
v
i
s
i
b
l
e
 
=
 
|
e
n
t
i
t
y
:
 
&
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
,
 
r
e
v
e
a
l
e
d
:
 
&
[
(
u
1
6
,
 
u
1
6
)
]
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
f
o
g
 
=
 
F
o
g
S
t
a
t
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
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
&
(
r
x
,
 
r
y
)
 
i
n
 
r
e
v
e
a
l
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
o
g
.
m
a
r
k
_
v
i
s
i
b
l
e
_
f
o
r
_
o
w
n
e
r
(
l
o
c
a
l
,
 
r
x
,
 
r
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
r
a
d
a
r
_
o
b
j
e
c
t
_
u
p
d
a
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
O
b
j
e
c
t
R
e
c
o
r
d
:
:
o
f
_
t
e
s
t
_
i
n
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
n
t
i
t
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
t
e
r
r
a
i
n
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
r
u
l
e
s
e
t
:
:
R
u
l
e
S
e
t
:
:
e
m
p
t
y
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
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
l
o
c
a
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
f
o
g
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
D
e
f
a
u
l
t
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
C
o
n
t
r
o
l
P
r
o
j
e
c
t
i
o
n
:
:
f
o
r
_
n
a
t
i
v
e
_
v
i
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
t
e
s
t
_
r
a
d
a
r
_
s
e
s
s
i
o
n
(
S
c
e
n
a
r
i
o
G
a
m
e
M
o
d
e
:
:
S
k
i
r
m
i
s
h
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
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
h
o
u
s
e
s
:
:
H
o
u
s
e
s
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
b
i
l
i
t
y
_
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
c
e
l
l
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
.
v
i
s
i
b
i
l
i
t
y
 
 
 
 
 
 
 
 
 
 
 
 
.
e
v
a
l
u
a
t
e
(
f
a
l
s
e
)
 
 
 
 
 
 
 
 
 
 
 
 
.
v
i
s
i
b
l
e
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
u
n
i
t
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
1
,
 
"
D
O
T
"
,
 
"
E
n
e
m
y
"
,
 
1
0
,
 
1
0
)
;
 
 
 
 
 
 
 
 
/
/
 
S
t
a
n
d
i
n
g
 
o
n
 
i
t
s
 
g
r
o
u
n
d
:
 
G
e
t
H
e
i
g
h
t
 
(
`
v
t
+
0
x
1
C
8
`
)
 
i
s
 
z
e
r
o
.
 
 
 
 
 
 
 
 
u
n
i
t
.
p
o
s
i
t
i
o
n
.
s
e
t
_
z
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
4
)
;
 
 
 
 
 
 
 
 
u
n
i
t
.
l
i
f
e
c
y
c
l
e
.
s
e
t
_
i
n
_
l
i
m
b
o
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
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
!
v
i
s
i
b
l
e
(
&
u
n
i
t
,
 
&
[
(
1
0
,
 
1
0
)
]
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
m
a
p
p
i
n
g
 
i
t
s
 
o
w
n
 
c
e
l
l
 
l
e
a
v
e
s
 
a
 
r
a
i
s
e
d
 
u
n
i
t
 
s
h
r
o
u
d
e
d
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
v
i
s
i
b
l
e
(
&
u
n
i
t
,
 
&
[
(
8
,
 
8
)
]
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
b
u
i
l
d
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
2
,
 
"
B
L
D
G
"
,
 
"
E
n
e
m
y
"
,
 
1
0
,
 
1
0
)
;
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
s
e
t
_
c
a
t
e
g
o
r
y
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
E
n
t
i
t
y
C
a
t
e
g
o
r
y
:
:
S
t
r
u
c
t
u
r
e
)
;
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
l
d
o
m
 
 
 
 
 
 
 
 
 
 
 
 
.
t
y
p
e
_
f
a
c
t
s
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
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
"
2
x
2
"
.
t
o
_
s
t
r
i
n
g
(
)
.
i
n
t
o
(
)
)
;
 
 
 
 
 
 
 
 
b
u
i
l
d
i
n
g
.
l
i
f
e
c
y
c
l
e
.
s
e
t
_
i
n
_
l
i
m
b
o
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
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
v
i
s
i
b
l
e
(
&
b
u
i
l
d
i
n
g
,
 
&
[
(
1
0
,
 
1
0
)
,
 
(
1
1
,
 
1
1
)
]
)
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
v
i
s
i
b
l
e
(
&
b
u
i
l
d
i
n
g
,
 
&
[
(
9
,
 
9
)
]
)
,
 
"
t
h
e
 
r
a
i
s
e
d
 
f
a
r
 
c
o
r
n
e
r
"
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
r
a
d
a
r
 
a
s
k
s
 
f
r
o
m
 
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
 
p
l
a
y
e
r
'
s
 
h
o
u
s
e
 
w
h
e
t
h
e
r
 
a
n
 
o
b
j
e
c
t
'
s
 
 
 
 
/
/
/
 
o
w
n
e
r
 
i
s
 
i
t
s
 
a
l
l
y
 
(
`
0
x
0
0
7
0
D
3
9
4
`
)
:
 
t
h
e
 
o
w
n
e
r
'
s
 
o
w
n
 
o
n
e
-
w
a
y
 
a
l
l
i
a
n
c
e
 
w
i
t
h
 
 
 
 
/
/
/
 
t
h
e
 
p
l
a
y
e
r
 
d
o
e
s
 
n
o
t
 
c
o
u
n
t
.
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
a
l
l
i
a
n
c
e
_
i
s
_
t
h
e
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
s
_
a
s
k
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
o
c
a
l
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
(
"
L
o
c
a
l
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
n
e
m
y
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
(
"
E
n
e
m
y
"
)
;
 
 
 
 
 
 
 
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
(
"
D
O
T
"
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
n
e
r
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
e
r
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
R
u
l
e
S
e
t
:
:
f
r
o
m
_
i
n
i
(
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
i
n
i
_
p
a
r
s
e
r
:
:
I
n
i
F
i
l
e
:
:
f
r
o
m
_
s
t
r
(
 
 
 
 
 
 
 
 
 
 
 
 
"
[
V
e
h
i
c
l
e
T
y
p
e
s
]
\
n
0
=
D
O
T
\
n
[
D
O
T
]
\
n
S
t
r
e
n
g
t
h
=
1
0
0
\
n
"
,
 
 
 
 
 
 
 
 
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
v
i
s
i
b
i
l
i
t
y
 
f
i
x
t
u
r
e
 
r
u
l
e
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
h
o
u
s
e
s
 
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
h
o
u
s
e
s
:
:
H
o
u
s
e
s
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
;
 
 
 
 
 
 
 
 
h
o
u
s
e
s
.
r
e
g
i
s
t
e
r
(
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
h
o
u
s
e
_
s
t
a
t
e
:
:
H
o
u
s
e
S
t
a
t
e
:
:
n
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
e
n
e
m
y
,
 
0
,
 
N
o
n
e
,
 
f
a
l
s
e
,
 
0
,
 
1
0
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
o
g
 
=
 
F
o
g
S
t
a
t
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
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
i
t
y
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
1
,
 
"
D
O
T
"
,
 
"
E
n
e
m
y
"
,
 
5
,
 
5
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
l
i
f
e
c
y
c
l
e
.
s
e
t
_
i
n
_
l
i
m
b
o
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
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
l
l
i
e
d
 
=
 
|
a
s
k
e
r
:
 
&
s
t
r
,
 
o
t
h
e
r
:
 
&
s
t
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
l
l
i
a
n
c
e
s
 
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
h
o
u
s
e
s
:
:
H
o
u
s
e
A
l
l
i
a
n
c
e
M
a
p
:
:
f
r
o
m
(
[
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
k
e
r
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
[
o
t
h
e
r
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
]
.
i
n
t
o
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
]
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
u
p
d
a
t
e
 
=
 
b
u
i
l
d
_
r
a
d
a
r
_
o
b
j
e
c
t
_
u
p
d
a
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
O
b
j
e
c
t
R
e
c
o
r
d
:
:
o
f
_
t
e
s
t
(
&
e
n
t
i
t
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
l
o
c
a
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
f
o
g
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
u
p
e
r
:
:
s
u
p
e
r
:
:
h
e
l
p
e
r
s
:
:
t
e
s
t
_
a
l
l
i
a
n
c
e
s
(
a
l
l
i
a
n
c
e
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
C
o
n
t
r
o
l
P
r
o
j
e
c
t
i
o
n
:
:
f
o
r
_
n
a
t
i
v
e
_
v
i
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
t
e
s
t
_
r
a
d
a
r
_
s
e
s
s
i
o
n
(
S
c
e
n
a
r
i
o
G
a
m
e
M
o
d
e
:
:
S
k
i
r
m
i
s
h
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
h
o
u
s
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
i
n
t
e
r
n
e
r
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
b
i
l
i
t
y
_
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
m
a
t
c
h
 
u
p
d
a
t
e
.
v
i
s
i
b
i
l
i
t
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
R
e
g
i
s
t
r
a
t
i
o
n
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
:
:
M
o
b
i
l
e
(
f
a
c
t
s
)
 
=
>
 
f
a
c
t
s
.
a
l
l
i
e
d
_
w
i
t
h
_
c
u
r
r
e
n
t
_
p
l
a
y
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
a
d
a
r
R
e
g
i
s
t
r
a
t
i
o
n
V
i
s
i
b
i
l
i
t
y
F
a
c
t
s
:
:
B
u
i
l
d
i
n
g
(
_
)
 
=
>
 
u
n
r
e
a
c
h
a
b
l
e
!
(
"
D
O
T
 
i
s
 
a
 
v
e
h
i
c
l
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
a
l
l
i
e
d
(
"
L
o
c
a
l
"
,
 
"
E
n
e
m
y
"
)
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
a
l
l
i
e
d
(
"
E
n
e
m
y
"
,
 
"
L
o
c
a
l
"
)
)
;
 
 
 
 
}
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
r
a
d
a
r
_
v
i
s
i
b
i
l
i
t
y
_
i
n
v
i
s
i
b
l
e
_
i
n
_
g
a
m
e
_
i
s
_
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
t
y
p
e
_
i
n
v
i
s
i
b
i
l
i
t
y
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
o
c
a
l
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
(
"
L
o
c
a
l
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
n
e
m
y
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
(
"
E
n
e
m
y
"
)
;
 
 
 
 
 
 
 
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
(
"
D
O
T
"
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
n
e
r
 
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
i
n
t
e
r
n
:
:
t
e
s
t
_
i
n
t
e
r
n
e
r
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
R
u
l
e
S
e
t
:
:
f
r
o
m
_
i
n
i
(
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
i
n
i
_
p
a
r
s
e
r
:
:
I
n
i
F
i
l
e
:
:
f
r
o
m
_
s
t
r
(
 
 
 
 
 
 
 
 
 
 
 
 
"
[
V
e
h
i
c
l
e
T
y
p
e
s
]
\
n
0
=
D
O
T
\
n
[
D
O
T
]
\
n
S
t
r
e
n
g
t
h
=
1
0
0
\
n
I
n
v
i
s
i
b
l
e
I
n
G
a
m
e
=
y
e
s
\
n
"
,
 
 
 
 
 
 
 
 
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
v
i
s
i
b
i
l
i
t
y
 
f
i
x
t
u
r
e
 
r
u
l
e
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
h
o
u
s
e
s
 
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
h
o
u
s
e
s
:
:
H
o
u
s
e
s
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
;
 
 
 
 
 
 
 
 
h
o
u
s
e
s
.
r
e
g
i
s
t
e
r
(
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
h
o
u
s
e
_
s
t
a
t
e
:
:
H
o
u
s
e
S
t
a
t
e
:
:
n
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
e
n
e
m
y
,
 
0
,
 
N
o
n
e
,
 
f
a
l
s
e
,
 
0
,
 
1
0
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
f
o
g
 
=
 
F
o
g
S
t
a
t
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
;
 
 
 
 
 
 
 
 
f
o
g
.
m
a
r
k
_
v
i
s
i
b
l
e
_
f
o
r
_
o
w
n
e
r
(
l
o
c
a
l
,
 
5
,
 
5
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
i
t
y
 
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
:
:
t
e
s
t
_
d
e
f
a
u
l
t
(
1
,
 
"
D
O
T
"
,
 
"
E
n
e
m
y
"
,
 
5
,
 
5
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
l
i
f
e
c
y
c
l
e
.
s
e
t
_
i
n
_
l
i
m
b
o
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
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
u
p
d
a
t
e
 
=
 
b
u
i
l
d
_
r
a
d
a
r
_
o
b
j
e
c
t
_
u
p
d
a
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
&
c
r
a
t
e
:
:
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
:
:
O
b
j
e
c
t
R
e
c
o
r
d
:
:
o
f
_
t
e
s
t
(
&
e
n
t
i
t
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
l
o
c
a
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
f
o
g
,
 
 
 
 
 
 
 
 
 
 
 
 
&
D
e
f
a
u
l
t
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
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
C
o
n
t
r
o
l
P
r
o
j
e
c
t
i
o
n
:
:
f
o
r
_
n
a
t
i
v
e
_
v
i
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
t
e
s
t
_
r
a
d
a
r
_
s
e
s
s
i
o
n
(
S
c
e
n
a
r
i
o
G
a
m
e
M
o
d
e
:
:
S
k
i
r
m
i
s
h
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
h
o
u
s
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
i
n
t
e
r
n
e
r
)
,
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
b
i
l
i
t
y
_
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
u
p
d
a
t
e
.
v
i
s
i
b
i
l
i
t
y
.
e
v
a
l
u
a
t
e
(
f
a
l
s
e
)
.
v
i
s
i
b
l
e
)
;
 
 
 
 
}
}
/
/
/
 
W
h
a
t
 
t
h
e
 
r
a
d
a
r
 
r
e
a
d
s
 
o
f
 
o
n
e
 
o
b
j
e
c
t
 
t
h
a
t
 
i
t
s
 
r
e
c
o
r
d
 
d
o
e
s
 
n
o
t
 
c
a
r
r
y
,
/
/
/
 
c
a
p
t
u
r
e
d
 
i
n
t
o
 
t
h
e
 
r
e
c
o
r
d
 
(
`
a
p
p
:
:
p
r
e
s
e
n
t
a
t
i
o
n
:
:
f
r
a
m
e
_
s
c
e
n
e
:
:
S
c
e
n
e
F
a
c
t
s
`
)
/
/
/
 
b
y
 
t
h
e
 
f
u
n
c
t
i
o
n
s
 
t
h
e
 
r
a
d
a
r
 
a
s
k
e
d
 
o
f
 
t
h
e
 
o
b
j
e
c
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
 
D
e
b
u
g
,
 
D
e
f
a
u
l
t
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
a
d
a
r
F
a
c
t
s
 
{
 
 
 
 
/
/
/
 
[
`
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
`
]
.
 
 
 
 
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
:
 
b
o
o
l
,
 
 
 
 
/
/
/
 
A
 
S
t
r
u
c
t
u
r
e
'
s
 
[
`
p
a
r
s
e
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
_
s
i
z
e
`
]
 
o
f
 
i
t
s
 
t
y
p
e
'
s
 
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
.
 
 
 
 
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
 
O
p
t
i
o
n
<
(
u
3
2
,
 
u
3
2
)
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
p
o
s
e
:
:
o
b
j
e
c
t
_
l
o
c
a
t
i
o
n
`
 
(
L
o
c
a
t
i
o
n
 
`
+
0
x
9
C
`
)
 
o
n
 
t
h
e
 
m
a
p
.
 
 
 
 
l
o
c
a
t
i
o
n
:
 
[
i
3
2
;
 
3
]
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
p
o
s
e
:
:
e
n
t
i
t
y
_
n
a
v
i
g
a
t
i
o
n
_
c
e
l
l
_
i
d
e
n
t
i
t
y
`
 
(
G
e
t
C
e
l
l
,
 
v
t
+
0
x
1
C
4
)
 
o
n
 
 
 
 
/
/
/
 
t
h
e
 
m
a
p
;
 
`
N
o
n
e
`
 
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
a
p
 
o
r
 
w
h
e
n
 
i
t
 
f
a
i
l
s
.
 
 
 
 
n
a
v
i
g
a
t
i
o
n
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
>
,
 
 
 
 
/
/
/
 
`
r
a
d
a
r
_
c
o
m
b
a
t
_
f
l
a
s
h
.
r
e
m
a
i
n
i
n
g
`
 
a
t
 
t
h
e
 
c
o
m
m
i
t
t
e
d
 
b
i
n
a
r
y
 
f
r
a
m
e
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
c
o
m
b
a
t
_
f
l
a
s
h
_
r
e
m
a
i
n
i
n
g
:
 
i
3
2
,
 
 
 
 
/
/
/
 
`
G
a
m
e
E
n
t
i
t
y
:
:
d
i
s
g
u
i
s
e
_
h
o
u
s
e
(
f
a
l
s
e
,
 
l
o
c
a
l
 
p
l
a
y
e
r
,
 
a
l
l
i
e
d
)
`
 
f
o
r
 
 
 
 
/
/
/
 
`
a
l
l
i
e
d
`
 
f
a
l
s
e
 
a
n
d
 
t
r
u
e
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
d
i
s
g
u
i
s
e
_
h
o
u
s
e
:
 
[
O
p
t
i
o
n
<
I
n
t
e
r
n
e
d
I
d
>
;
 
2
]
,
 
 
 
 
/
/
/
 
A
 
r
a
d
a
r
 
c
l
i
c
k
'
s
 
c
e
l
l
 
w
o
r
d
s
 
f
o
r
 
i
t
 
(
`
0
x
0
0
6
5
6
7
E
F
.
.
0
x
0
0
6
5
6
8
2
8
`
)
:
 
 
 
 
/
/
/
 
`
S
i
m
u
l
a
t
i
o
n
:
:
n
a
v
i
g
a
t
i
o
n
_
t
a
r
g
e
t
_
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
`
 
w
i
t
h
 
n
o
 
r
e
q
u
e
s
t
e
r
,
 
 
 
 
/
/
/
 
t
r
u
n
c
a
t
e
d
 
a
n
d
 
p
a
c
k
e
d
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
c
l
i
c
k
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
(
i
1
6
,
 
i
1
6
)
>
,
}
i
m
p
l
 
R
a
d
a
r
F
a
c
t
s
 
{
 
 
 
 
/
/
/
 
C
a
p
t
u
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
 
l
i
v
e
 
w
o
r
l
d
:
 
`
l
o
c
a
t
i
o
n
`
 
i
s
 
 
 
 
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
p
o
s
e
:
:
o
b
j
e
c
t
_
l
o
c
a
t
i
o
n
`
 
o
n
 
t
h
e
 
m
a
p
,
 
`
c
e
l
l
s
`
 
t
h
e
 
c
a
p
t
u
r
e
'
s
 
 
 
 
/
/
/
 
i
s
o
l
a
t
e
d
 
q
u
e
r
y
 
o
f
 
t
h
e
 
m
a
p
,
 
`
o
b
s
e
r
v
e
r
`
 
t
h
e
 
l
o
c
a
l
 
p
l
a
y
e
r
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
a
p
t
u
r
e
(
 
 
 
 
 
 
 
 
e
n
t
i
t
y
:
 
&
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
g
a
m
e
_
e
n
t
i
t
y
:
:
G
a
m
e
E
n
t
i
t
y
,
 
 
 
 
 
 
 
 
l
o
c
a
t
i
o
n
:
 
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
c
o
m
p
o
n
e
n
t
s
:
:
D
r
i
v
e
C
o
o
r
d
,
 
 
 
 
 
 
 
 
s
i
m
:
 
&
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
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
,
 
 
 
 
 
 
 
 
r
u
l
e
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
r
u
l
e
s
:
:
r
u
l
e
s
e
t
:
:
R
u
l
e
S
e
t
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
Q
u
e
r
y
<
'
_
>
>
,
 
 
 
 
 
 
 
 
b
i
n
a
r
y
_
f
r
a
m
e
:
 
u
3
2
,
 
 
 
 
 
 
 
 
o
b
s
e
r
v
e
r
:
 
O
p
t
i
o
n
<
I
n
t
e
r
n
e
d
I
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
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
:
 
e
n
e
m
y
_
s
e
n
s
e
d
_
p
r
e
f
i
l
t
e
r
(
e
n
t
i
t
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
:
 
(
e
n
t
i
t
y
.
c
a
t
e
g
o
r
y
(
)
 
=
=
 
E
n
t
i
t
y
C
a
t
e
g
o
r
y
:
:
S
t
r
u
c
t
u
r
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
h
e
n
(
|
|
 
p
a
r
s
e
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
_
s
i
z
e
(
e
n
t
i
t
y
.
s
e
l
d
o
m
.
t
y
p
e
_
f
a
c
t
s
.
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
)
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
l
o
c
a
t
i
o
n
:
 
[
l
o
c
a
t
i
o
n
.
x
,
 
l
o
c
a
t
i
o
n
.
y
,
 
l
o
c
a
t
i
o
n
.
z
]
,
 
 
 
 
 
 
 
 
 
 
 
 
n
a
v
i
g
a
t
i
o
n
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
s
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
c
e
l
l
s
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
g
r
o
u
n
d
_
p
o
s
e
:
:
e
n
t
i
t
y
_
n
a
v
i
g
a
t
i
o
n
_
c
e
l
l
_
i
d
e
n
t
i
t
y
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
n
t
i
t
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
(
r
u
l
e
s
,
 
s
i
m
.
i
n
t
e
r
n
e
r
(
)
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
k
(
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
m
b
a
t
_
f
l
a
s
h
_
r
e
m
a
i
n
i
n
g
:
 
e
n
t
i
t
y
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
l
d
o
m
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
a
d
a
r
_
c
o
m
b
a
t
_
f
l
a
s
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
m
a
i
n
i
n
g
(
b
i
n
a
r
y
_
f
r
a
m
e
 
a
s
 
i
3
2
)
,
 
 
 
 
 
 
 
 
 
 
 
 
d
i
s
g
u
i
s
e
_
h
o
u
s
e
:
 
[
f
a
l
s
e
,
 
t
r
u
e
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
a
l
l
i
e
d
|
 
e
n
t
i
t
y
.
d
i
s
g
u
i
s
e
_
h
o
u
s
e
(
f
a
l
s
e
,
 
o
b
s
e
r
v
e
r
,
 
a
l
l
i
e
d
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
c
l
i
c
k
_
c
e
l
l
:
 
s
i
m
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
v
i
g
a
t
i
o
n
_
t
a
r
g
e
t
_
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
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
c
o
m
p
o
n
e
n
t
s
:
:
N
a
v
T
a
r
g
e
t
R
e
f
:
:
o
b
j
e
c
t
(
e
n
t
i
t
y
.
s
t
a
b
l
e
_
i
d
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
k
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
p
o
i
n
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
l
e
p
t
o
n
:
:
l
e
p
t
o
n
_
t
o
_
c
e
l
l
_
p
a
c
k
e
d
(
p
o
i
n
t
.
x
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
l
e
p
t
o
n
:
:
l
e
p
t
o
n
_
t
o
_
c
e
l
l
_
p
a
c
k
e
d
(
p
o
i
n
t
.
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
    pub(crate) fn location(&self) -> crate::sim::components::DriveCoord {
 
 
 
 
 
 
 
 
l
e
t
 
[
x
,
 
y
,
 
z
]
 
=
 
s
e
l
f
.
l
o
c
a
t
i
o
n
;
 
 
 
 
 
 
 
 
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
c
o
m
p
o
n
e
n
t
s
:
:
D
r
i
v
e
C
o
o
r
d
 
{
 
x
,
 
y
,
 
z
 
}
 
 
 
 
}
}