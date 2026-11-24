/
/
!
 
I
n
-
g
a
m
e
 
u
p
d
a
t
e
 
p
h
a
s
e
 
—
 
a
d
v
a
n
c
e
s
 
f
i
x
e
d
-
s
t
e
p
 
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
,
 
t
r
i
g
g
e
r
s
,
 
p
a
t
h
 
g
r
i
d
s
,
 
a
n
d
 
a
t
l
a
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
 
C
a
m
e
r
a
 
c
o
n
t
r
o
l
 
l
i
v
e
s
 
i
n
 
`
i
n
p
u
t
:
:
c
a
m
e
r
a
`
.
 
B
u
i
l
d
i
n
g
 
a
n
i
m
a
t
i
o
n
s
,
 
d
a
m
a
g
e
 
f
i
r
e
s
,
 
s
i
d
e
b
a
r
/
/
!
 
U
I
 
t
i
c
k
,
 
a
n
d
 
s
o
u
n
d
 
p
l
a
y
b
a
c
k
 
l
i
v
e
 
i
n
 
`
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
i
m
`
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
 
t
h
e
 
a
p
p
 
l
a
y
e
r
 
—
 
m
a
y
 
d
e
p
e
n
d
 
o
n
 
e
v
e
r
y
t
h
i
n
g
.
#
[
c
f
g
(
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
l
e
m
e
t
r
y
-
d
a
s
h
b
o
a
r
d
"
)
]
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
t
i
m
e
:
:
I
n
s
t
a
n
t
;
u
s
e
 
s
t
d
:
:
p
a
t
h
:
:
P
a
t
h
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
a
p
p
:
:
A
p
p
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
a
p
p
:
:
i
n
p
u
t
:
:
c
o
m
m
a
n
d
s
:
:
{
p
r
e
f
e
r
r
e
d
_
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
 
p
r
e
f
e
r
r
e
d
_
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
_
n
a
m
e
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
a
p
p
:
:
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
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
e
s
s
i
o
n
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
a
p
p
:
:
t
y
p
e
s
:
:
S
I
M
_
T
I
C
K
_
M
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
r
e
p
l
a
y
:
:
{
R
e
p
l
a
y
L
o
g
,
 
S
c
e
n
a
r
i
o
S
e
r
v
i
c
e
I
n
p
u
t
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
s
i
m
:
:
t
r
i
g
g
e
r
_
r
u
n
t
i
m
e
:
:
T
r
i
g
g
e
r
E
f
f
e
c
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
w
o
r
l
d
:
:
{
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
,
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
,
 
S
i
m
F
r
a
m
e
O
u
t
p
u
t
,
 
T
i
c
k
L
a
n
e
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
u
i
:
:
g
a
m
e
_
s
c
r
e
e
n
:
:
G
a
m
e
S
c
r
e
e
n
;
/
/
/
 
D
i
r
e
c
t
o
r
y
 
f
o
r
 
R
u
s
t
-
o
n
l
y
 
d
e
t
e
r
m
i
n
i
s
t
i
c
 
d
i
a
g
n
o
s
t
i
c
 
l
o
g
s
.
c
o
n
s
t
 
R
E
P
L
A
Y
S
_
D
I
R
:
 
&
s
t
r
 
=
 
"
r
e
p
l
a
y
s
"
;
/
/
/
 
P
e
r
s
i
s
t
 
a
n
d
 
c
o
n
s
u
m
e
 
t
h
e
 
i
n
-
m
e
m
o
r
y
 
d
e
t
e
r
m
i
n
i
s
t
i
c
 
d
i
a
g
n
o
s
t
i
c
 
l
o
g
.
/
/
/
/
/
/
 
T
h
e
 
l
o
g
 
l
i
v
e
s
 
o
n
 
t
h
e
 
a
p
p
-
o
w
n
e
d
 
d
i
a
g
n
o
s
t
i
c
s
 
o
w
n
e
r
 
(
F
1
0
)
 
a
n
d
 
i
s
 
a
p
p
e
n
d
e
d
/
/
/
 
e
v
e
r
y
 
r
e
c
o
r
d
e
d
 
t
i
c
k
.
 
C
a
l
l
 
t
h
i
s
 
a
t
 
e
v
e
r
y
 
s
e
g
m
e
n
t
-
c
l
o
s
i
n
g
 
l
i
f
e
c
y
c
l
e
 
p
o
i
n
t
 
—
/
/
/
 
m
a
t
c
h
 
t
e
a
r
d
o
w
n
,
 
n
e
w
 
m
a
t
c
h
 
i
n
s
t
a
l
l
,
 
i
n
-
s
c
e
n
a
r
i
o
 
l
o
a
d
 
b
e
f
o
r
e
 
c
o
m
m
i
t
,
 
a
n
d
 
a
p
p
/
/
/
 
e
x
i
t
 
—
 
s
o
 
e
v
e
r
y
 
t
i
m
e
l
i
n
e
 
l
e
a
v
e
s
 
a
 
r
i
c
h
 
c
o
m
m
a
n
d
+
h
a
s
h
 
t
r
a
c
e
 
f
o
r
 
d
e
s
y
n
c
/
/
/
 
d
i
a
g
n
o
s
i
s
.
 
T
h
i
s
 
J
S
O
N
 
a
r
t
i
f
a
c
t
 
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
 
t
h
e
 
f
i
x
e
d
 
n
a
t
i
v
e
 
r
e
c
o
r
d
i
n
g
/
/
/
 
s
t
r
e
a
m
 
i
n
 
`
s
i
m
:
:
r
e
p
l
a
y
`
.
 
N
o
-
o
p
 
w
h
e
n
 
n
o
t
h
i
n
g
 
w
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
.
 
A
 
s
u
c
c
e
s
s
f
u
l
/
/
/
 
w
r
i
t
e
 
c
o
n
s
u
m
e
s
 
t
h
e
 
l
o
g
 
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
 
t
e
a
r
d
o
w
n
 
h
o
o
k
s
 
d
o
 
n
o
t
 
d
u
p
l
i
c
a
t
e
 
i
t
;
 
a
n
y
/
/
/
 
f
a
i
l
u
r
e
 
r
e
s
t
o
r
e
s
 
i
t
 
f
o
r
 
a
 
l
a
t
e
r
 
r
e
t
r
y
.
 
W
r
i
t
e
s
/
/
/
 
`
r
e
p
l
a
y
s
/
r
e
p
l
a
y
_
t
i
c
k
{
t
i
c
k
}
_
{
u
n
i
x
_
s
e
c
s
}
.
j
s
o
n
`
,
 
t
a
k
i
n
g
 
a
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
i
n
g
/
/
/
 
`
_
n
`
 
s
u
f
f
i
x
 
i
n
s
t
e
a
d
 
o
f
 
r
e
p
l
a
c
i
n
g
 
a
 
s
e
g
m
e
n
t
 
a
l
r
e
a
d
y
 
p
u
b
l
i
s
h
e
d
 
u
n
d
e
r
 
t
h
e
/
/
/
 
s
a
m
e
 
`
(
t
i
c
k
,
 
u
n
i
x
 
s
e
c
o
n
d
)
`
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
 
f
l
u
s
h
_
r
e
p
l
a
y
_
l
o
g
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
l
e
t
 
c
a
n
_
f
i
n
i
s
h
_
q
u
e
u
e
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
i
v
e
_
n
e
t
w
o
r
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
;
 
 
 
 
#
[
c
f
g
(
n
o
t
(
a
l
l
(
f
e
a
t
u
r
e
 
=
 
"
w
a
s
m
"
,
 
t
a
r
g
e
t
_
a
r
c
h
 
=
 
"
w
a
s
m
3
2
"
,
 
t
a
r
g
e
t
_
o
s
 
=
 
"
u
n
k
n
o
w
n
"
)
)
)
]
 
 
 
 
l
e
t
 
c
a
n
_
f
i
n
i
s
h
_
q
u
e
u
e
 
=
 
c
a
n
_
f
i
n
i
s
h
_
q
u
e
u
e
 
&
&
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
g
r
a
p
h
i
c
s
_
l
o
s
t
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
;
 
 
 
 
l
e
t
 
a
c
t
i
v
e
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
;
 
 
 
 
l
e
t
 
s
e
s
s
i
o
n
_
t
i
c
k
 
=
 
m
a
t
c
h
 
r
e
p
l
a
y
_
f
l
u
s
h
_
f
a
c
t
s
(
 
 
 
 
 
 
 
 
&
m
u
t
 
a
c
t
i
v
e
.
s
i
m
_
r
u
n
t
i
m
e
,
 
 
 
 
 
 
 
 
a
c
t
i
v
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
r
e
p
l
a
y
_
l
o
g
.
a
s
_
m
u
t
(
)
,
 
 
 
 
 
 
 
 
a
c
t
i
v
e
.
f
r
a
m
e
_
s
t
o
p
p
e
d
,
 
 
 
 
 
 
 
 
c
a
n
_
f
i
n
i
s
h
_
q
u
e
u
e
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
R
e
p
l
a
y
F
l
u
s
h
:
:
S
e
a
l
e
d
(
t
i
c
k
)
 
=
>
 
t
i
c
k
,
 
 
 
 
 
 
 
 
R
e
p
l
a
y
F
l
u
s
h
:
:
Q
u
e
u
e
H
a
n
d
o
f
f
(
p
e
n
d
i
n
g
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
w
o
r
k
e
r
 
s
t
o
p
p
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
 
n
e
t
w
o
r
k
 
q
u
e
u
e
.
 
U
s
e
 
t
h
e
 
s
a
m
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
l
i
v
e
 
c
o
m
p
l
e
t
i
o
n
 
a
s
 
a
n
 
o
r
d
i
n
a
r
y
 
p
a
s
s
 
b
e
f
o
r
e
 
s
e
a
l
i
n
g
.
 
 
 
 
 
 
 
 
 
 
 
 
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
o
u
t
p
u
t
(
s
t
a
t
e
,
 
p
e
n
d
i
n
g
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
 
a
c
t
i
v
e
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
a
l
_
r
e
p
l
a
y
_
l
o
g
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
a
c
t
i
v
e
.
s
i
m
_
r
u
n
t
i
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
c
t
i
v
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
r
e
p
l
a
y
_
l
o
g
.
a
s
_
m
u
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
c
t
i
v
e
.
f
r
a
m
e
_
s
t
o
p
p
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
}
 
 
 
 
}
;
 
 
 
 
w
r
i
t
e
_
r
e
p
l
a
y
_
l
o
g
(
s
t
a
t
e
,
 
s
e
s
s
i
o
n
_
t
i
c
k
)
;
}
/
/
/
 
A
 
p
a
n
i
c
k
e
d
 
f
r
a
m
e
 
m
a
y
 
h
a
v
e
 
w
r
i
t
t
e
n
 
o
n
l
y
 
a
 
p
r
e
f
i
x
.
 
K
e
e
p
 
t
h
e
 
r
e
c
o
r
d
e
d
/
/
/
 
d
i
a
g
n
o
s
t
i
c
 
j
o
u
r
n
a
l
 
w
i
t
h
o
u
t
 
r
e
s
u
m
i
n
g
 
t
h
a
t
 
f
r
a
m
e
 
o
r
 
s
e
a
l
i
n
g
 
i
t
s
 
w
o
r
l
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
 
p
r
e
s
e
r
v
e
_
r
e
p
l
a
y
_
a
f
t
e
r
_
p
a
n
i
c
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
l
e
t
 
s
e
s
s
i
o
n
_
t
i
c
k
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
)
 
 
 
 
 
 
 
 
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
 
|
r
t
|
 
r
t
.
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
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
)
;
 
 
 
 
w
r
i
t
e
_
r
e
p
l
a
y
_
l
o
g
(
s
t
a
t
e
,
 
s
e
s
s
i
o
n
_
t
i
c
k
)
;
}
f
n
 
w
r
i
t
e
_
r
e
p
l
a
y
_
l
o
g
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
s
e
s
s
i
o
n
_
t
i
c
k
:
 
u
6
4
)
 
{
 
 
 
 
m
a
t
c
h
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
f
l
u
s
h
_
t
o
(
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
_
t
i
c
k
,
 
 
 
 
 
 
 
 
P
a
t
h
:
:
n
e
w
(
R
E
P
L
A
Y
S
_
D
I
R
)
,
 
 
 
 
 
 
 
 
r
e
p
l
a
y
_
f
l
u
s
h
_
t
i
m
e
(
)
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
O
k
(
S
o
m
e
(
f
l
u
s
h
)
)
 
=
>
 
l
o
g
:
:
i
n
f
o
!
(
 
 
 
 
 
 
 
 
 
 
 
 
"
D
e
t
e
r
m
i
n
i
s
t
i
c
 
d
i
a
g
n
o
s
t
i
c
 
l
o
g
 
f
l
u
s
h
e
d
:
 
{
}
 
t
i
c
k
s
 
-
>
 
{
}
"
,
 
 
 
 
 
 
 
 
 
 
 
 
f
l
u
s
h
.
t
i
c
k
_
c
o
u
n
t
,
 
 
 
 
 
 
 
 
 
 
 
 
f
l
u
s
h
.
p
a
t
h
.
d
i
s
p
l
a
y
(
)
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
O
k
(
N
o
n
e
)
 
=
>
 
{
}
 
 
 
 
 
 
 
 
E
r
r
(
e
)
 
=
>
 
l
o
g
:
:
e
r
r
o
r
!
(
"
D
i
a
g
n
o
s
t
i
c
-
l
o
g
 
f
l
u
s
h
 
f
a
i
l
e
d
:
 
{
e
}
"
)
,
 
 
 
 
}
}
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
 
t
h
e
 
i
n
i
t
i
a
l
 
w
o
r
l
d
 
b
e
f
o
r
e
 
e
i
t
h
e
r
 
a
 
f
r
a
m
e
 
o
r
 
a
 
s
k
i
r
m
i
s
h
 
c
h
e
a
t
 
c
a
n
 
c
h
a
n
g
e
 
i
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
 
p
r
e
p
a
r
e
_
r
e
p
l
a
y
_
r
e
c
o
r
d
i
n
g
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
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
r
t
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
)
 
{
 
 
 
 
 
 
 
 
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
r
e
p
l
a
y
:
:
R
e
p
l
a
y
L
a
u
n
c
h
I
n
p
u
t
;
 
 
 
 
 
 
 
 
l
e
t
 
c
a
m
p
a
i
g
n
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
.
n
e
t
w
o
r
k
_
a
u
t
h
o
r
e
d
_
s
t
a
r
t
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
u
n
c
h
 
=
 
c
a
m
p
a
i
g
n
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
c
a
m
p
a
i
g
n
|
 
R
e
p
l
a
y
L
a
u
n
c
h
I
n
p
u
t
:
:
M
a
p
H
o
u
s
e
s
(
&
c
a
m
p
a
i
g
n
.
a
u
t
h
o
r
e
d
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
.
n
e
t
w
o
r
k
_
s
e
t
u
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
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
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
t
a
r
t
u
p
.
o
f
f
l
i
n
e
_
l
a
u
n
c
h
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
R
e
p
l
a
y
L
a
u
n
c
h
I
n
p
u
t
:
:
S
l
o
t
s
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
l
e
t
 
_
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
g
e
t
_
o
r
_
b
e
g
i
n
_
r
e
p
l
a
y
(
r
t
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
r
e
t
a
i
n
_
r
e
p
l
a
y
_
s
t
a
r
t
u
p
(
 
 
 
 
 
 
 
 
 
 
 
 
r
t
,
 
 
 
 
 
 
 
 
 
 
 
 
l
a
u
n
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
o
a
d
e
d
_
m
a
p
_
s
o
u
r
c
e
.
a
s
_
r
e
f
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
o
a
d
e
d
_
m
a
p
_
h
a
s
h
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
r
e
p
l
a
y
:
:
R
e
p
l
a
y
S
t
a
r
t
O
p
t
i
o
n
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
r
y
_
f
r
a
m
e
_
n
e
t
w
o
r
k
:
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
l
i
v
e
_
n
e
t
w
o
r
k
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
v
e
|
 
l
i
v
e
.
d
i
s
p
a
t
c
h
e
s
_
e
v
e
r
y
_
f
r
a
m
e
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
q
u
i
c
k
_
c
o
o
p
_
s
t
a
r
t
s
:
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
s
s
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
e
t
w
o
r
k
_
w
o
l
_
s
t
a
r
t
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
s
t
a
r
t
|
 
s
t
a
r
t
.
q
u
i
c
k
_
c
o
o
p
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
e
r
s
o
n
a
l
_
r
u
l
e
s
:
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
t
i
v
e
_
r
u
l
e
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
o
w
n
e
r
|
 
o
w
n
e
r
.
p
e
r
s
o
n
a
l
_
r
u
l
e
s
(
)
.
c
l
o
n
e
(
)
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
a
m
p
a
i
g
n
_
c
a
r
r
y
_
o
v
e
r
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
.
n
e
t
w
o
r
k
_
c
a
m
p
a
i
g
n
_
c
a
r
r
y
_
o
v
e
r
(
)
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
 
T
i
m
e
l
i
n
e
-
b
o
u
n
d
a
r
y
 
c
l
o
s
e
 
(
n
e
w
 
m
a
t
c
h
 
i
n
s
t
a
l
l
,
 
i
n
-
s
c
e
n
a
r
i
o
 
l
o
a
d
)
:
 
a
 
w
r
i
t
e
/
/
/
 
f
a
i
l
u
r
e
 
d
i
s
c
a
r
d
s
 
t
h
e
 
s
e
g
m
e
n
t
 
i
n
s
t
e
a
d
 
o
f
 
r
e
t
a
i
n
i
n
g
 
i
t
,
 
s
o
 
t
h
e
 
n
e
x
t
/
/
/
 
t
i
m
e
l
i
n
e
 
c
a
n
 
n
e
v
e
r
 
a
p
p
e
n
d
 
u
n
d
e
r
 
t
h
e
 
p
r
e
v
i
o
u
s
 
t
i
m
e
l
i
n
e
'
s
 
h
e
a
d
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
l
o
s
e
_
r
e
p
l
a
y
_
s
e
g
m
e
n
t
_
f
o
r
_
n
e
w
_
t
i
m
e
l
i
n
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
/
/
 
T
h
e
 
c
l
i
e
n
t
 
c
a
n
 
c
o
n
t
i
n
u
e
 
i
n
 
t
h
i
s
 
s
c
e
n
a
r
i
o
 
a
f
t
e
r
 
a
 
d
e
v
e
l
o
p
e
r
 
c
l
o
s
e
s
 
i
t
s
 
 
 
 
/
/
 
r
e
p
l
a
y
.
 
D
e
l
i
v
e
r
 
t
h
e
 
f
r
a
m
e
'
s
 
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
 
a
n
d
 
n
e
t
w
o
r
k
 
t
a
i
l
 
a
s
 
u
s
u
a
l
.
 
 
 
 
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
t
i
c
k
(
s
t
a
t
e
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
 
a
c
t
i
v
e
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
;
 
 
 
 
l
e
t
 
s
e
s
s
i
o
n
_
t
i
c
k
 
=
 
s
e
a
l
_
r
e
p
l
a
y
_
l
o
g
(
 
 
 
 
 
 
 
 
&
a
c
t
i
v
e
.
s
i
m
_
r
u
n
t
i
m
e
,
 
 
 
 
 
 
 
 
a
c
t
i
v
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
r
e
p
l
a
y
_
l
o
g
.
a
s
_
m
u
t
(
)
,
 
 
 
 
 
 
 
 
a
c
t
i
v
e
.
f
r
a
m
e
_
s
t
o
p
p
e
d
,
 
 
 
 
)
;
 
 
 
 
m
a
t
c
h
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
 
 
 
 
 
 
 
 
.
c
l
o
s
e
_
s
e
g
m
e
n
t
_
f
o
r
_
n
e
w
_
t
i
m
e
l
i
n
e
(
s
e
s
s
i
o
n
_
t
i
c
k
,
 
P
a
t
h
:
:
n
e
w
(
R
E
P
L
A
Y
S
_
D
I
R
)
,
 
r
e
p
l
a
y
_
f
l
u
s
h
_
t
i
m
e
(
)
)
 
 
 
 
{
 
 
 
 
 
 
 
 
O
k
(
S
o
m
e
(
f
l
u
s
h
)
)
 
=
>
 
l
o
g
:
:
i
n
f
o
!
(
 
 
 
 
 
 
 
 
 
 
 
 
"
D
e
t
e
r
m
i
n
i
s
t
i
c
 
d
i
a
g
n
o
s
t
i
c
 
l
o
g
 
f
l
u
s
h
e
d
:
 
{
}
 
t
i
c
k
s
 
-
>
 
{
}
"
,
 
 
 
 
 
 
 
 
 
 
 
 
f
l
u
s
h
.
t
i
c
k
_
c
o
u
n
t
,
 
 
 
 
 
 
 
 
 
 
 
 
f
l
u
s
h
.
p
a
t
h
.
d
i
s
p
l
a
y
(
)
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
O
k
(
N
o
n
e
)
 
=
>
 
{
}
 
 
 
 
 
 
 
 
E
r
r
(
e
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
D
i
a
g
n
o
s
t
i
c
-
l
o
g
 
c
l
o
s
e
 
f
a
i
l
e
d
 
a
t
 
t
i
m
e
l
i
n
e
 
b
o
u
n
d
a
r
y
;
 
s
e
g
m
e
n
t
 
d
i
s
c
a
r
d
e
d
:
 
{
e
}
"
)
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
e
n
u
m
 
R
e
p
l
a
y
F
l
u
s
h
 
{
 
 
 
 
S
e
a
l
e
d
(
u
6
4
)
,
 
 
 
 
Q
u
e
u
e
H
a
n
d
o
f
f
(
T
h
r
e
a
d
e
d
T
i
c
k
)
,
}
f
n
 
r
e
p
l
a
y
_
f
l
u
s
h
_
f
a
c
t
s
(
 
 
 
 
h
o
s
t
:
 
&
m
u
t
 
s
u
p
e
r
:
:
s
i
m
_
h
o
s
t
:
:
S
i
m
H
o
s
t
,
 
 
 
 
m
u
t
 
r
e
p
l
a
y
_
l
o
g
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
e
p
l
a
y
L
o
g
>
,
 
 
 
 
m
u
t
 
f
r
a
m
e
_
s
t
o
p
p
e
d
:
 
b
o
o
l
,
 
 
 
 
c
a
n
_
f
i
n
i
s
h
_
q
u
e
u
e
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
e
p
l
a
y
F
l
u
s
h
 
{
 
 
 
 
/
/
 
A
 
l
i
f
e
c
y
c
l
e
 
w
r
i
t
e
 
m
a
y
 
a
l
r
e
a
d
y
 
h
a
v
e
 
r
e
c
l
a
i
m
e
d
 
t
h
e
 
w
o
r
l
d
.
 
T
h
e
 
r
e
s
u
l
t
 
 
 
 
/
/
 
s
t
i
l
l
 
b
e
l
o
n
g
s
 
i
n
 
t
h
e
 
j
o
u
r
n
a
l
 
b
e
f
o
r
e
 
t
h
e
 
e
n
d
p
o
i
n
t
 
i
s
 
r
e
a
d
 
f
r
o
m
 
i
t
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
p
e
n
d
i
n
g
)
 
=
 
t
a
k
e
_
t
h
r
e
a
d
e
d
_
t
i
c
k
(
h
o
s
t
,
 
r
e
p
l
a
y
_
l
o
g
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
 
 
 
 
 
 
 
 
i
f
 
c
a
n
_
f
i
n
i
s
h
_
q
u
e
u
e
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
p
e
n
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
u
t
p
u
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
o
k
_
a
n
d
(
|
o
u
t
p
u
t
|
 
o
u
t
p
u
t
.
n
e
t
w
o
r
k
_
w
a
i
t
i
n
g
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
e
p
l
a
y
F
l
u
s
h
:
:
Q
u
e
u
e
H
a
n
d
o
f
f
(
p
e
n
d
i
n
g
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
r
a
m
e
_
s
t
o
p
p
e
d
 
|
=
 
p
e
n
d
i
n
g
.
o
u
t
p
u
t
.
i
s
_
e
r
r
(
)
;
 
 
 
 
}
 
 
 
 
R
e
p
l
a
y
F
l
u
s
h
:
:
S
e
a
l
e
d
(
s
e
a
l
_
r
e
p
l
a
y
_
l
o
g
(
h
o
s
t
,
 
r
e
p
l
a
y
_
l
o
g
,
 
f
r
a
m
e
_
s
t
o
p
p
e
d
)
)
}
f
n
 
s
e
a
l
_
r
e
p
l
a
y
_
l
o
g
(
 
 
 
 
h
o
s
t
:
 
&
s
u
p
e
r
:
:
s
i
m
_
h
o
s
t
:
:
S
i
m
H
o
s
t
,
 
 
 
 
r
e
p
l
a
y
_
l
o
g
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
e
p
l
a
y
L
o
g
>
,
 
 
 
 
f
r
a
m
e
_
s
t
o
p
p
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
 
u
6
4
 
{
 
 
 
 
l
e
t
 
S
o
m
e
(
r
t
)
 
=
 
h
o
s
t
.
h
o
m
e
_
r
u
n
t
i
m
e
(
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
 
0
;
 
 
 
 
}
;
 
 
 
 
i
f
 
!
f
r
a
m
e
_
s
t
o
p
p
e
d
 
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
l
o
g
)
 
=
 
r
e
p
l
a
y
_
l
o
g
 
{
 
 
 
 
 
 
 
 
l
o
g
.
f
i
n
i
s
h
(
&
r
t
.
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
)
;
 
 
 
 
}
 
 
 
 
r
t
.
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
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
}
f
n
 
r
e
p
l
a
y
_
f
l
u
s
h
_
t
i
m
e
(
)
 
-
>
 
u
6
4
 
{
 
 
 
 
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
t
i
m
e
:
:
S
y
s
t
e
m
T
i
m
e
:
:
n
o
w
(
)
 
 
 
 
 
 
 
 
.
d
u
r
a
t
i
o
n
_
s
i
n
c
e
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
t
i
m
e
:
:
U
N
I
X
_
E
P
O
C
H
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
d
|
 
d
.
a
s
_
s
e
c
s
(
)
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
 
R
o
u
t
e
 
a
n
 
a
d
m
i
t
t
e
d
 
n
a
t
i
v
e
 
r
e
s
u
l
t
 
a
f
t
e
r
 
i
t
s
 
i
n
-
H
o
u
s
e
 
V
o
x
 
w
a
i
t
 
a
n
d
 
c
a
l
l
b
a
c
k
s
.
/
/
/
 
T
h
e
 
p
e
n
d
i
n
g
 
w
a
i
t
 
i
s
 
s
e
r
v
i
c
e
d
 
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
u
s
p
e
n
d
e
d
 
f
r
a
m
e
'
s
 
c
l
i
e
n
t
 
b
o
u
n
d
a
r
y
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
 
d
r
i
v
e
_
l
o
c
a
l
_
p
l
a
y
e
r
_
o
u
t
c
o
m
e
_
e
x
i
t
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
w
a
l
l
_
m
s
:
 
u
6
4
)
 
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
t
e
.
f
r
o
n
t
e
n
d
.
s
c
r
e
e
n
,
 
G
a
m
e
S
c
r
e
e
n
:
:
I
n
G
a
m
e
)
 
 
 
 
 
 
 
 
|
|
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
c
e
n
a
r
i
o
_
e
x
i
t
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
 
 
 
 
 
 
 
 
|
|
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
n
a
r
r
a
t
i
v
e
_
s
y
n
c
.
p
e
n
d
i
n
g
(
)
 
 
 
 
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
 
S
o
m
e
(
o
w
n
e
r
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
o
c
a
l
_
p
l
a
y
e
r
_
o
w
n
e
r
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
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
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
o
u
t
c
o
m
e
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
r
t
|
 
&
r
t
.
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
s
i
m
|
 
s
i
m
.
p
e
n
d
i
n
g
_
o
u
t
c
o
m
e
_
w
a
i
t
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
s
i
m
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
&
o
w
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
o
w
n
e
r
|
 
s
i
m
.
r
e
a
d
y
_
o
u
t
c
o
m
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
o
w
n
e
r
)
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
l
e
t
 
S
o
m
e
(
o
u
t
c
o
m
e
)
 
=
 
o
u
t
c
o
m
e
.
m
a
p
(
|
o
u
t
c
o
m
e
|
 
o
u
t
c
o
m
e
.
k
i
n
d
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
;
 
 
 
 
}
;
 
 
 
 
/
/
 
d
o
c
s
/
s
p
a
w
n
.
m
d
 
"
W
a
t
c
h
i
n
g
"
:
 
a
 
l
a
u
n
c
h
e
r
'
s
 
w
a
t
c
h
e
r
 
i
s
 
n
o
n
e
 
o
f
 
t
h
e
 
p
l
a
y
e
r
s
,
 
 
 
 
/
/
 
s
o
 
t
h
e
 
H
o
u
s
e
 
i
t
 
s
t
a
n
d
s
 
i
n
 
d
e
c
i
d
i
n
g
 
e
n
d
s
 
t
h
e
 
w
a
t
c
h
 
w
i
t
h
 
n
o
 
v
e
r
d
i
c
t
 
o
r
 
 
 
 
/
/
 
s
c
o
r
e
 
p
a
g
e
 
o
f
 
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
,
 
a
n
d
 
i
t
s
 
l
a
u
n
c
h
 
w
i
t
h
 
n
o
 
r
e
s
u
l
t
.
 
 
 
 
i
f
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
e
x
t
e
r
n
a
l
_
l
a
u
n
c
h
 
&
&
 
s
u
p
e
r
:
:
w
a
t
c
h
i
n
g
:
:
a
c
t
i
v
e
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
l
o
g
:
:
i
n
f
o
!
(
"
T
h
e
 
w
a
t
c
h
e
d
 
m
a
t
c
h
 
i
s
 
d
e
c
i
d
e
d
;
 
t
h
e
 
w
a
t
c
h
e
r
 
l
e
a
v
e
s
 
i
t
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
a
p
p
:
:
A
p
p
:
:
l
e
a
v
e
_
n
e
t
w
o
r
k
_
w
a
i
t
_
t
o
_
m
a
i
n
_
m
e
n
u
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
}
 
 
 
 
/
/
 
T
h
e
 
l
o
s
e
r
 
g
e
t
s
 
t
h
e
 
l
a
s
t
 
w
o
r
d
.
 
T
h
e
 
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
 
p
u
b
l
i
s
h
e
d
 
t
h
i
s
 
r
e
s
u
l
t
 
o
n
 
 
 
 
/
/
 
i
t
s
 
o
w
n
 
f
r
a
m
e
,
 
t
h
e
 
s
a
m
e
 
o
n
e
 
a
 
h
e
a
d
l
e
s
s
 
o
r
 
r
e
p
l
a
y
 
r
u
n
 
p
u
b
l
i
s
h
e
s
,
 
a
n
d
 
n
o
 
 
 
 
/
/
 
f
u
r
t
h
e
r
 
f
r
a
m
e
 
r
u
n
s
 
w
h
i
l
e
 
i
t
 
w
a
i
t
s
.
 
W
i
t
h
 
`
C
u
s
t
o
m
 
E
n
d
 
G
a
m
e
 
M
o
v
i
e
`
 
o
n
,
 
o
n
l
y
 
 
 
 
/
/
 
w
h
a
t
 
f
o
l
l
o
w
s
 
h
e
r
e
 
w
a
i
t
s
 
f
o
r
 
t
h
e
 
l
o
s
i
n
g
 
c
o
m
m
a
n
d
e
r
'
s
 
c
l
i
p
:
 
t
h
e
 
c
a
r
d
,
 
t
h
e
 
 
 
 
/
/
 
t
e
a
r
d
o
w
n
 
a
n
d
 
t
h
e
 
s
c
o
r
e
 
p
a
g
e
.
 
 
 
 
i
f
 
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
c
o
m
m
a
n
d
e
r
_
f
e
e
d
b
a
c
k
:
:
o
w
e
_
t
h
e
_
v
e
r
d
i
c
t
_
a
_
c
l
i
p
(
s
t
a
t
e
,
 
w
a
l
l
_
m
s
)
 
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
o
g
:
:
i
n
f
o
!
(
 
 
 
 
 
 
 
 
"
M
a
t
c
h
 
e
n
d
 
r
e
a
d
y
 
f
o
r
 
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
 
'
{
o
w
n
e
r
}
'
:
 
{
}
"
,
 
 
 
 
 
 
 
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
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
e
x
i
t
:
:
o
u
t
c
o
m
e
_
t
i
t
l
e
(
o
u
t
c
o
m
e
)
 
 
 
 
)
;
 
 
 
 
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
A
p
p
:
:
r
e
c
o
r
d
_
m
a
t
c
h
_
r
e
s
u
l
t
(
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
m
a
t
c
h
 
o
u
t
c
o
m
e
 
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
O
u
t
c
o
m
e
K
i
n
d
:
:
V
i
c
t
o
r
y
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
c
n
c
n
e
t
:
:
E
x
t
e
r
n
a
l
M
a
t
c
h
R
e
s
u
l
t
:
:
W
o
n
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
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
O
u
t
c
o
m
e
K
i
n
d
:
:
D
e
f
e
a
t
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
c
n
c
n
e
t
:
:
E
x
t
e
r
n
a
l
M
a
t
c
h
R
e
s
u
l
t
:
:
L
o
s
t
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
,
 
 
 
 
)
;
 
 
 
 
/
/
6
8
5
6
7
0
/
6
8
5
D
C
0
 
c
l
e
a
r
5
B
F
4
5
0
 
b
e
f
o
r
e
 
e
i
t
h
e
r
 
o
u
t
c
o
m
e
 
f
a
d
e
.
 
W
i
t
h
 
`
C
u
s
t
o
m
 
E
n
d
 
 
 
 
/
/
 
G
a
m
e
 
M
o
v
i
e
`
 
o
n
,
 
t
h
i
s
 
r
o
u
t
e
 
w
a
i
t
e
d
 
f
o
r
 
t
h
e
 
l
o
s
i
n
g
 
c
o
m
m
a
n
d
e
r
'
s
 
c
l
i
p
,
 
s
o
 
 
 
 
/
/
 
t
h
e
 
v
e
r
d
i
c
t
 
b
e
l
o
w
 
i
s
 
t
h
e
 
f
i
r
s
t
 
t
h
i
n
g
 
s
a
i
d
 
a
f
t
e
r
 
t
h
e
 
l
o
s
e
r
.
 
W
i
t
h
 
t
h
e
 
 
 
 
/
/
 
s
w
i
t
c
h
 
o
f
f
,
 
t
h
i
s
 
c
u
t
s
 
a
 
c
l
i
p
 
s
t
i
l
l
 
p
l
a
y
i
n
g
.
 
 
 
 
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
r
a
d
a
r
_
m
o
v
i
e
:
:
r
e
t
i
r
e
(
s
t
a
t
e
,
 
w
a
l
l
_
m
s
)
;
 
 
 
 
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
c
h
r
o
n
o
_
s
c
r
e
e
n
:
:
r
e
t
i
r
e
(
s
t
a
t
e
,
 
w
a
l
l
_
m
s
)
;
 
 
 
 
/
/
 
T
h
e
 
r
e
s
u
l
t
'
s
 
o
w
n
 
l
i
n
e
,
 
w
h
e
n
 
a
 
c
l
i
p
 
w
a
s
 
s
t
i
l
l
 
i
n
 
i
t
s
 
w
a
y
.
 
 
 
 
/
/
 
 
 
 
/
/
 
T
h
e
 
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
 
e
m
i
t
t
e
d
 
i
t
 
o
n
 
t
h
e
 
k
i
l
l
 
f
r
a
m
e
 
(
`
F
l
a
g
_
T
o
_
W
i
n
 
0
x
0
0
4
F
C
B
A
9
`
 
/
 
 
 
 
/
/
 
`
F
l
a
g
_
T
o
_
L
o
s
e
 
0
x
0
0
4
F
C
D
A
1
`
)
.
 
W
i
t
h
 
`
C
u
s
t
o
m
 
E
n
d
 
G
a
m
e
 
M
o
v
i
e
`
 
o
n
 
i
t
 
w
a
s
 
n
o
t
 
 
 
 
/
/
 
d
e
l
i
v
e
r
e
d
 
t
h
e
r
e
,
 
b
e
c
a
u
s
e
 
t
h
e
 
c
l
i
p
 
t
h
a
t
 
k
i
l
l
 
e
a
r
n
s
 
w
o
u
l
d
 
h
a
v
e
 
c
l
e
a
r
e
d
 
i
t
 
 
 
 
/
/
 
(
`
R
a
d
a
r
M
o
v
i
e
C
o
m
m
a
n
d
:
:
A
n
n
o
u
n
c
e
`
 
-
>
 
`
c
l
e
a
r
_
e
v
a
_
q
u
e
u
e
s
`
 
+
 
`
s
u
s
p
e
n
d
_
e
v
a
`
)
.
 
 
 
 
/
/
 
T
h
e
 
c
l
i
p
 
l
a
y
e
r
 
s
a
y
s
 
i
t
 
a
s
 
s
o
o
n
 
a
s
 
n
o
 
c
l
i
p
 
i
s
 
i
n
 
t
h
e
 
w
a
y
;
 
o
n
e
 
s
t
i
l
l
 
 
 
 
/
/
 
p
l
a
y
i
n
g
 
w
h
e
n
 
t
h
e
 
r
e
s
u
l
t
 
w
a
s
 
p
u
b
l
i
s
h
e
d
 
l
e
a
v
e
s
 
i
t
 
t
o
 
h
e
r
e
.
 
E
i
t
h
e
r
 
w
a
y
 
i
t
 
 
 
 
/
/
 
i
s
 
s
a
i
d
 
o
n
c
e
.
 
A
 
c
l
i
p
 
r
e
t
i
r
e
d
 
i
n
 
i
t
s
 
p
r
e
l
u
d
e
 
l
e
a
v
e
s
 
i
t
s
 
E
V
A
 
s
u
s
p
e
n
d
 
f
o
r
 
 
 
 
/
/
 
R
a
d
a
r
C
l
a
s
s
:
:
A
I
'
s
 
n
e
x
t
 
p
a
s
s
,
 
s
o
 
t
h
a
t
 
p
a
s
s
'
s
 
r
e
s
u
m
e
 
i
s
 
t
a
k
e
n
 
f
i
r
s
t
.
 
 
 
 
i
f
 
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
c
o
m
m
a
n
d
e
r
_
f
e
e
d
b
a
c
k
:
:
t
a
k
e
_
w
i
t
h
h
e
l
d
_
v
e
r
d
i
c
t
_
l
i
n
e
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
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
r
a
d
a
r
_
m
o
v
i
e
:
:
r
e
s
u
m
e
_
e
v
a
_
o
u
t
s
i
d
e
_
p
r
e
l
u
d
e
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
p
l
a
y
_
o
u
t
c
o
m
e
_
e
v
a
(
s
t
a
t
e
,
 
o
u
t
c
o
m
e
)
;
 
 
 
 
}
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
f
i
n
i
s
h
e
d
_
g
a
m
e
_
c
o
u
n
t
 
=
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
f
i
n
i
s
h
e
d
_
g
a
m
e
_
c
o
u
n
t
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
1
)
;
 
 
 
 
l
e
t
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
t
i
c
k
s
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
c
e
n
a
r
i
o
_
e
l
a
p
s
e
d
_
c
l
o
c
k
 
 
 
 
 
 
 
 
.
s
t
o
p
_
b
u
c
k
e
t
s
(
w
a
l
l
_
m
s
)
;
 
 
 
 
l
e
t
 
e
l
a
p
s
e
d
_
s
e
c
o
n
d
s
 
=
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
t
i
c
k
s
 
/
 
6
0
;
 
 
 
 
/
/
 
0
x
0
0
5
5
D
0
C
5
:
 
t
h
e
 
r
o
u
t
e
r
 
r
u
n
s
 
t
h
e
 
m
o
d
e
'
s
 
+
0
x
A
0
 
b
e
f
o
r
e
 
G
a
m
e
E
x
i
t
.
 
 
 
 
l
e
t
 
c
o
o
p
e
r
a
t
i
v
e
 
=
 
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
c
o
o
p
e
r
a
t
i
v
e
_
r
o
u
n
d
:
:
a
p
p
l
i
e
s
(
s
t
a
t
e
)
;
 
 
 
 
i
f
 
c
o
o
p
e
r
a
t
i
v
e
 
{
 
 
 
 
 
 
 
 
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
c
o
o
p
e
r
a
t
i
v
e
_
r
o
u
n
d
:
:
m
i
s
s
i
o
n
_
e
n
d
e
d
(
s
t
a
t
e
,
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
t
i
c
k
s
)
;
 
 
 
 
}
 
 
 
 
/
/
 
T
h
e
 
m
a
t
c
h
'
s
 
o
w
n
 
v
e
r
d
i
c
t
 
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
 
(
`
[
E
n
d
G
a
m
e
S
c
r
e
e
n
s
]
`
)
:
 
t
h
e
 
c
o
u
n
t
r
y
'
s
 
 
 
 
/
/
 
b
a
n
n
e
r
 
p
i
c
t
u
r
e
 
o
n
 
t
h
e
 
b
a
t
t
l
e
f
i
e
l
d
 
a
n
d
 
i
t
s
 
b
a
n
n
e
r
 
m
u
s
i
c
 
s
t
a
r
t
 
t
o
g
e
t
h
e
r
,
 
 
 
 
/
/
 
a
n
d
 
b
o
t
h
 
a
n
s
w
e
r
 
t
o
 
t
h
e
 
i
n
-
g
a
m
e
 
s
w
i
t
c
h
.
 
T
h
i
s
 
r
e
a
d
s
 
t
h
e
 
b
a
n
n
e
r
 
h
a
l
f
 
o
n
l
y
;
 
 
 
 
/
/
 
t
h
e
 
s
c
o
r
e
 
p
a
g
e
 
r
e
a
d
s
 
i
t
s
 
o
w
n
 
`
S
c
o
r
e
*
`
 
h
a
l
f
 
(
`
b
u
i
l
d
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
`
)
.
 
 
 
 
l
e
t
 
e
n
t
r
y
 
=
 
l
o
c
a
l
_
e
n
d
_
g
a
m
e
_
e
n
t
r
y
(
s
t
a
t
e
,
 
o
u
t
c
o
m
e
)
;
 
 
 
 
l
e
t
 
b
a
n
n
e
r
 
=
 
e
n
t
r
y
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
e
n
t
r
y
|
 
e
n
t
r
y
.
b
a
n
n
e
r
_
a
r
t
(
)
)
;
 
 
 
 
/
/
 
T
a
c
t
i
c
a
l
 
S
e
t
S
c
r
e
e
n
T
e
x
t
 
(
6
D
4
D
B
0
)
 
p
r
e
c
e
d
e
s
 
t
h
e
 
w
a
i
t
 
a
n
d
 
G
a
m
e
E
x
i
t
.
 
 
 
 
/
/
 
V
E
R
A
 
c
a
n
 
s
e
r
v
i
c
e
 
b
o
t
h
 
b
e
f
o
r
e
 
d
r
a
w
i
n
g
.
 
H
o
l
d
 
a
 
v
i
s
i
b
l
e
 
s
k
i
r
m
i
s
h
 
o
n
 
t
h
e
 
 
 
 
/
/
 
b
a
t
t
l
e
f
i
e
l
d
 
i
f
 
t
h
e
 
l
a
s
t
 
p
r
e
s
e
n
t
e
d
 
p
i
c
t
u
r
e
 
o
m
i
t
t
e
d
 
t
h
i
s
 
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
 
A
 
c
u
s
t
o
m
 
c
o
u
n
t
r
y
'
s
 
e
n
t
r
y
 
s
t
i
l
l
 
h
o
l
d
s
 
e
v
e
n
 
i
f
 
i
t
 
h
a
s
 
n
o
 
p
i
c
t
u
r
e
.
 
 
 
 
l
e
t
 
c
u
s
t
o
m
_
b
a
n
n
e
r
 
=
 
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
.
c
u
s
t
o
m
_
e
n
d
_
g
a
m
e
_
b
a
n
n
e
r
 
&
&
 
e
n
t
r
y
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
_
s
k
i
r
m
i
s
h
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
_
m
o
d
e
(
)
 
=
=
 
S
e
s
s
i
o
n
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
 
 
 
 
 
 
 
 
&
&
 
!
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
_
h
i
d
d
e
n
 
 
 
 
 
 
 
 
&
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
o
u
t
c
o
m
e
_
b
a
n
n
e
r
:
:
v
i
s
i
b
l
e
_
v
e
r
d
i
c
t
(
s
t
a
t
e
)
 
=
=
 
S
o
m
e
(
o
u
t
c
o
m
e
)
;
 
 
 
 
l
e
t
 
h
o
l
d
_
b
a
n
n
e
r
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
.
o
u
t
c
o
m
e
_
b
a
n
n
e
r
_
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
 
 
 
 
 
 
 
 
.
h
o
l
d
_
o
n
_
e
x
i
t
(
o
u
t
c
o
m
e
,
 
c
u
s
t
o
m
_
b
a
n
n
e
r
,
 
v
i
s
i
b
l
e
_
s
k
i
r
m
i
s
h
)
;
 
 
 
 
l
o
g
:
:
i
n
f
o
!
(
 
 
 
 
 
 
 
 
"
M
a
t
c
h
 
e
n
d
:
 
v
e
r
d
i
c
t
 
e
n
t
r
y
=
{
}
 
c
a
r
d
=
{
}
 
h
o
l
d
_
b
a
n
n
e
r
=
{
h
o
l
d
_
b
a
n
n
e
r
}
"
,
 
 
 
 
 
 
 
 
e
n
t
r
y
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
,
 
 
 
 
 
 
 
 
b
a
n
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
(
)
,
 
 
 
 
)
;
 
 
 
 
/
/
 
T
h
e
 
t
h
e
m
e
 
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
 
v
e
r
d
i
c
t
,
 
n
o
t
 
t
o
 
t
h
e
 
c
a
r
d
.
 
I
t
 
s
t
a
r
t
s
 
h
e
r
e
,
 
a
f
t
e
r
 
 
 
 
/
/
 
a
n
y
 
c
l
i
p
 
t
h
e
 
r
e
s
u
l
t
 
w
a
i
t
e
d
 
f
o
r
:
 
a
 
p
l
a
y
i
n
g
 
c
l
i
p
 
h
o
l
d
s
 
t
h
e
 
m
u
s
i
c
,
 
a
n
d
 
a
 
 
 
 
/
/
 
h
e
l
d
 
s
t
r
e
a
m
 
r
e
f
u
s
e
s
 
a
 
n
e
w
 
s
o
n
g
 
(
`
P
l
a
y
F
i
l
e
 
@
 
0
x
0
0
4
0
7
B
6
0
`
)
.
 
O
n
e
 
b
e
a
t
 
l
a
t
e
r
 
 
 
 
/
/
 
t
h
e
 
s
c
o
r
e
 
p
a
g
e
 
a
s
k
s
 
f
o
r
 
i
t
s
 
o
w
n
 
`
S
c
o
r
e
*
`
 
h
a
l
f
,
 
w
h
i
c
h
 
i
s
 
a
 
n
o
-
o
p
 
w
h
e
n
 
 
 
 
/
/
 
t
h
i
s
 
n
a
m
e
 
i
s
 
a
l
r
e
a
d
y
 
p
l
a
y
i
n
g
.
 
 
 
 
s
t
a
r
t
_
v
e
r
d
i
c
t
_
t
h
e
m
e
(
s
t
a
t
e
,
 
o
u
t
c
o
m
e
,
 
w
a
l
l
_
m
s
)
;
 
 
 
 
l
e
t
 
t
i
t
l
e
 
=
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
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
e
x
i
t
:
:
o
u
t
c
o
m
e
_
t
i
t
l
e
(
o
u
t
c
o
m
e
)
;
 
 
 
 
l
e
t
 
d
e
t
a
i
l
 
=
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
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
e
x
i
t
:
:
o
u
t
c
o
m
e
_
d
e
t
a
i
l
(
o
u
t
c
o
m
e
)
;
 
 
 
 
l
e
t
 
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
 
=
 
i
f
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
.
n
e
t
w
o
r
k
_
a
u
t
h
o
r
e
d
_
s
t
a
r
t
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
(
)
 
{
 
 
 
 
 
 
 
 
s
u
p
e
r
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
e
x
i
t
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
E
x
i
t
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
:
:
A
u
t
h
o
r
e
d
C
a
m
p
a
i
g
n
R
e
s
u
l
t
(
o
u
t
c
o
m
e
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
s
u
p
e
r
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
e
x
i
t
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
e
x
i
t
_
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
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
_
m
o
d
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
c
o
m
e
,
            state.match_state.map_basic.skip_score.unwrap_or(false),
 
 
 
 
 
 
 
 
 
 
 
 
c
o
o
p
e
r
a
t
i
v
e
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
t
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
d
e
t
a
i
l
,
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
b
u
i
l
d
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
(
s
t
a
t
e
,
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
t
i
c
k
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
b
u
i
l
d
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
(
s
t
a
t
e
,
 
e
l
a
p
s
e
d
_
s
e
c
o
n
d
s
,
 
f
a
l
s
e
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
;
 
 
 
 
/
/
 
N
a
t
i
v
e
 
c
a
m
p
a
i
g
n
 
v
i
c
t
o
r
i
e
s
 
e
n
t
e
r
 
t
h
e
 
s
t
a
n
d
a
l
o
n
e
 
d
i
a
l
o
g
 
`
0
x
1
0
3
`
;
 
c
a
m
p
a
i
g
n
 
 
 
 
/
/
 
d
e
f
e
a
t
s
 
t
a
k
e
 
a
 
s
e
p
a
r
a
t
e
 
p
r
o
m
p
t
 
p
a
t
h
.
 
O
n
l
y
 
G
a
m
e
M
o
d
e
!
=
0
 
t
a
k
e
s
 
t
h
e
 
g
e
n
e
r
i
c
 
 
 
 
/
/
 
`
S
c
o
r
e
D
i
a
l
o
g
_
_
R
u
n
 
0
x
5
C
9
7
2
0
`
 
/
 
S
C
O
R
E
-
t
h
e
m
e
 
h
a
n
d
o
f
f
.
 
 
 
 
l
e
t
 
c
a
s
c
a
d
e
 
=
 
 
 
 
 
 
 
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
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
e
x
i
t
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
E
x
i
t
C
a
s
c
a
d
e
:
:
s
t
a
r
t
_
h
o
l
d
i
n
g
_
b
a
n
n
e
r
(
 
 
 
 
 
 
 
 
 
 
 
 
w
a
l
l
_
m
s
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
,
 
 
 
 
 
 
 
 
 
 
 
 
h
o
l
d
_
b
a
n
n
e
r
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
h
a
l
f
 
t
h
e
 
b
e
a
t
 
d
r
a
w
s
 
i
s
 
d
e
c
i
d
e
d
 
h
e
r
e
,
 
o
n
c
e
,
 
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
-
d
e
r
i
v
e
d
:
 
 
 
 
 
 
 
 
/
/
 
`
c
o
m
p
l
e
t
e
_
o
u
t
c
o
m
e
`
 
c
l
e
a
r
s
 
t
h
e
 
H
o
u
s
e
'
s
 
W
o
n
 
f
l
a
g
 
t
h
e
 
m
o
m
e
n
t
 
t
h
e
 
s
i
m
'
s
 
 
 
 
 
 
 
 
/
/
 
o
w
n
 
V
o
x
 
w
a
i
t
 
e
n
d
s
,
 
w
h
i
c
h
 
i
s
 
l
o
n
g
 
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
 
r
o
u
t
e
r
 
r
u
n
s
.
 
N
a
t
i
v
e
 
 
 
 
 
 
 
 
/
/
 
k
e
e
p
s
 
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
n
 
i
t
s
 
s
c
r
e
e
n
 
t
e
x
t
 
o
b
j
e
c
t
 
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
 
r
e
a
s
o
n
.
 
 
 
 
 
 
 
 
.
w
i
t
h
_
v
e
r
d
i
c
t
(
o
u
t
c
o
m
e
)
;
 
 
 
 
/
/
 
T
h
e
 
c
a
r
d
 
h
a
s
 
b
e
e
n
 
u
p
 
s
i
n
c
e
 
t
h
e
 
r
e
s
u
l
t
 
w
a
s
 
p
u
b
l
i
s
h
e
d
.
 
I
f
 
a
 
c
l
i
p
 
p
l
a
y
e
d
 
 
 
 
/
/
 
u
n
d
e
r
 
i
t
,
 
t
h
a
t
 
b
e
a
t
 
i
s
 
a
l
r
e
a
d
y
 
s
p
e
n
t
 
a
n
d
 
t
h
e
 
f
a
d
e
 
m
a
y
 
s
t
a
r
t
 
a
s
 
s
o
o
n
 
a
s
 
 
 
 
/
/
 
t
h
e
 
c
l
i
p
 
e
n
d
s
;
 
a
 
v
e
r
d
i
c
t
 
w
i
t
h
 
n
o
 
c
l
i
p
 
s
t
i
l
l
 
g
e
t
s
 
t
h
e
 
f
u
l
l
 
b
e
a
t
 
f
r
o
m
 
 
 
 
/
/
 
h
e
r
e
.
 
 
 
 
l
e
t
 
c
a
s
c
a
d
e
 
=
 
i
f
 
c
u
s
t
o
m
_
b
a
n
n
e
r
 
 
 
 
 
 
 
 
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
c
a
r
d
_
a
t
)
 
=
 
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
c
o
m
m
a
n
d
e
r
_
f
e
e
d
b
a
c
k
:
:
v
e
r
d
i
c
t
_
c
a
r
d
_
s
h
o
w
n
_
a
t
_
m
s
(
s
t
a
t
e
)
 
 
 
 
{
 
 
 
 
 
 
 
 
c
a
s
c
a
d
e
.
w
i
t
h
_
b
a
n
n
e
r
_
h
o
l
d
_
u
n
t
i
l
(
 
 
 
 
 
 
 
 
 
 
 
 
c
a
r
d
_
a
t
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
m
a
t
c
h
_
r
u
n
t
i
m
e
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
e
x
i
t
:
:
B
A
N
N
E
R
_
H
O
L
D
_
M
S
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
c
a
s
c
a
d
e
 
 
 
 
}
;
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
c
e
n
a
r
i
o
_
e
x
i
t
 
=
 
S
o
m
e
(
c
a
s
c
a
d
e
)
;
}
/
/
/
 
T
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
'
s
 
o
w
n
 
`
[
E
n
d
G
a
m
e
S
c
r
e
e
n
s
]
`
 
e
n
t
r
y
 
f
o
r
 
t
h
e
 
r
e
s
u
l
t
 
j
u
s
t
/
/
/
 
a
d
m
i
t
t
e
d
:
 
i
t
s
 
p
i
c
t
u
r
e
 
a
n
d
 
m
u
s
i
c
,
 
o
r
 
`
N
o
n
e
`
 
w
h
e
n
 
t
h
e
 
r
u
l
e
s
 
s
e
t
 
n
a
m
e
s
 
n
o
t
h
i
n
g
/
/
/
 
f
o
r
 
t
h
i
s
 
c
o
u
n
t
r
y
 
a
n
d
 
h
a
l
f
.
f
n
 
l
o
c
a
l
_
e
n
d
_
g
a
m
e
_
e
n
t
r
y
(
 
 
 
 
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
 
 
 
o
u
t
c
o
m
e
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
O
u
t
c
o
m
e
K
i
n
d
,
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
e
n
d
_
g
a
m
e
:
:
E
n
d
G
a
m
e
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
<
'
_
>
>
 
{
 
 
 
 
l
e
t
 
s
i
m
 
=
 
&
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
)
?
.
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
;
 
 
 
 
/
/
 
A
 
m
i
s
s
i
o
n
 
o
w
n
s
 
i
t
s
 
o
w
n
 
r
e
s
u
l
t
 
s
c
r
e
e
n
s
;
 
t
h
e
 
m
a
t
c
h
 
c
a
r
d
 
i
s
 
a
 
m
a
t
c
h
'
s
.
 
 
 
 
i
f
 
s
i
m
.
s
e
s
s
i
o
n
(
)
.
u
s
e
s
_
c
a
m
p
a
i
g
n
_
w
o
r
l
d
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
 
 
 
 
l
e
t
 
h
o
u
s
e
 
=
 
s
i
m
 
 
 
 
 
 
 
 
.
s
e
s
s
i
o
n
(
)
 
 
 
 
 
 
 
 
.
c
u
r
r
e
n
t
_
h
o
u
s
e
(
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
o
w
n
e
r
|
 
s
i
m
.
h
o
u
s
e
s
(
)
.
g
e
t
(
&
o
w
n
e
r
)
)
?
;
 
 
 
 
l
e
t
 
k
i
n
d
 
=
 
m
a
t
c
h
 
o
u
t
c
o
m
e
 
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
O
u
t
c
o
m
e
K
i
n
d
:
:
V
i
c
t
o
r
y
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
e
n
d
_
g
a
m
e
:
:
E
n
d
G
a
m
e
K
i
n
d
:
:
V
i
c
t
o
r
y
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
O
u
t
c
o
m
e
K
i
n
d
:
:
D
e
f
e
a
t
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
e
n
d
_
g
a
m
e
:
:
E
n
d
G
a
m
e
K
i
n
d
:
:
D
e
f
e
a
t
 
 
 
 
 
 
 
 
}
 
 
 
 
}
;
 
 
 
 
l
e
t
 
c
o
u
n
t
r
y
 
=
 
s
i
m
.
r
e
s
o
l
v
e
(
h
o
u
s
e
.
c
o
u
n
t
r
y
(
)
?
)
;
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
r
u
l
e
s
(
)
?
 
 
 
 
 
 
 
 
.
e
n
d
_
g
a
m
e
_
s
c
r
e
e
n
s
(
)
 
 
 
 
 
 
 
 
.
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
(
c
o
u
n
t
r
y
,
 
k
i
n
d
)
}
/
/
/
 
T
h
e
 
b
a
t
t
l
e
f
i
e
l
d
'
s
 
o
w
n
 
t
h
e
m
e
 
f
o
r
 
t
h
e
 
r
e
s
u
l
t
 
(
`
[
E
n
d
G
a
m
e
S
c
r
e
e
n
s
]
 
*
M
u
s
i
c
=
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
t
 
r
u
n
s
 
w
h
e
n
 
t
h
e
 
v
e
r
d
i
c
t
 
i
s
 
t
a
k
e
n
,
 
a
f
t
e
r
 
a
n
y
 
c
l
i
p
 
t
h
e
 
r
e
s
u
l
t
 
w
a
i
t
e
d
 
f
o
r
,
/
/
/
 
o
n
e
 
b
e
a
t
 
b
e
f
o
r
e
 
t
h
e
 
s
c
o
r
e
 
p
a
g
e
 
a
s
k
s
 
f
o
r
 
i
t
s
 
o
w
n
 
`
S
c
o
r
e
*
`
 
h
a
l
f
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
t
a
r
t
_
v
e
r
d
i
c
t
_
t
h
e
m
e
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
o
u
t
c
o
m
e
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
O
u
t
c
o
m
e
K
i
n
d
,
 
 
 
 
w
a
l
l
_
m
s
:
 
u
6
4
,
)
 
{
 
 
 
 
i
f
 
!
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
.
c
u
s
t
o
m
_
e
n
d
_
g
a
m
e
_
b
a
n
n
e
r
 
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
 
t
h
e
m
e
 
=
 
l
o
c
a
l
_
e
n
d
_
g
a
m
e
_
e
n
t
r
y
(
s
t
a
t
e
,
 
o
u
t
c
o
m
e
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
e
n
t
r
y
|
 
e
n
t
r
y
.
b
a
n
n
e
r
_
m
u
s
i
c
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
)
;
 
 
 
 
l
e
t
 
S
o
m
e
(
t
h
e
m
e
)
 
=
 
t
h
e
m
e
 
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
a
s
s
e
t
s
)
 
=
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
m
a
n
a
g
e
r
(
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
;
 
 
 
 
}
;
 
 
 
 
s
t
a
t
e
.
a
u
d
i
o
.
p
l
a
y
_
t
h
e
m
e
(
&
t
h
e
m
e
,
 
a
s
s
e
t
s
,
 
w
a
l
l
_
m
s
)
;
 
 
 
 
l
o
g
:
:
i
n
f
o
!
(
"
M
a
t
c
h
 
e
n
d
:
 
t
h
e
 
b
a
t
t
l
e
f
i
e
l
d
 
t
h
e
m
e
 
s
w
i
t
c
h
e
s
 
t
o
 
'
{
t
h
e
m
e
}
'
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
e
s
u
l
t
'
s
 
o
w
n
 
E
V
A
 
l
i
n
e
,
 
s
p
o
k
e
n
 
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
 
`
V
o
x
C
l
a
s
s
`
 
o
w
n
e
r
.
/
/
/
/
/
/
 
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
F
l
a
g
_
T
o
_
W
i
n
 
0
x
0
0
4
F
C
B
A
9
`
 
/
 
`
F
l
a
g
_
T
o
_
L
o
s
e
 
0
x
0
0
4
F
C
D
A
1
`
 
s
a
y
 
i
t
 
w
i
t
h
/
/
/
 
`
E
D
X
 
=
 
-
1
`
;
 
[
`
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
s
o
u
n
d
_
d
i
s
p
a
t
c
h
:
:
o
u
t
c
o
m
e
_
e
v
a
_
e
v
e
n
t
`
]
/
/
/
 
o
w
n
s
 
t
h
a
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
 
f
o
r
 
t
h
e
 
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
'
s
 
e
v
e
n
t
,
 
a
n
d
 
t
h
i
s
 
r
e
p
l
a
y
s
 
t
h
e
 
s
a
m
e
/
/
/
 
s
e
l
e
c
t
i
o
n
 
w
h
e
n
 
t
h
e
 
f
r
a
m
e
'
s
 
d
e
l
i
v
e
r
y
 
w
i
t
h
h
e
l
d
 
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
 
f
o
r
 
a
 
c
l
i
p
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
a
p
p
:
:
c
o
m
m
a
n
d
e
r
_
f
e
e
d
b
a
c
k
:
:
w
i
t
h
h
o
l
d
s
_
v
e
r
d
i
c
t
_
l
i
n
e
`
]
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
 
p
l
a
y
_
o
u
t
c
o
m
e
_
e
v
a
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
o
u
t
c
o
m
e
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
O
u
t
c
o
m
e
K
i
n
d
,
)
 
{
 
 
 
 
l
e
t
 
c
a
m
p
a
i
g
n
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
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
_
o
r
(
|
r
u
n
t
i
m
e
|
 
r
u
n
t
i
m
e
.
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
.
s
e
s
s
i
o
n
(
)
.
u
s
e
s
_
c
a
m
p
a
i
g
n
_
w
o
r
l
d
(
)
)
;
 
 
 
 
l
e
t
 
e
v
e
n
t
 
=
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
s
o
u
n
d
_
d
i
s
p
a
t
c
h
:
:
o
u
t
c
o
m
e
_
e
v
a
_
e
v
e
n
t
(
o
u
t
c
o
m
e
,
 
c
a
m
p
a
i
g
n
)
;
 
 
 
 
l
e
t
 
(
S
o
m
e
(
s
f
x
)
,
 
S
o
m
e
(
c
a
t
a
l
o
g
)
,
 
S
o
m
e
(
a
s
s
e
t
s
)
)
 
=
 
(
 
 
 
 
 
 
 
 
s
t
a
t
e
.
a
u
d
i
o
.
s
f
x
_
p
l
a
y
e
r
.
a
s
_
m
u
t
(
)
,
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
a
u
d
i
o
_
c
a
t
a
l
o
g
(
)
,
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
m
a
n
a
g
e
r
(
)
,
 
 
 
 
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
;
 
 
 
 
}
;
 
 
 
 
i
f
 
s
f
x
.
p
l
a
y
_
e
v
a
(
e
v
e
n
t
,
 
N
o
n
e
,
 
c
a
t
a
l
o
g
.
e
v
a
(
)
,
 
a
s
s
e
t
s
,
 
c
a
t
a
l
o
g
.
i
n
d
e
x
(
)
)
 
{
 
 
 
 
 
 
 
 
l
o
g
:
:
i
n
f
o
!
(
"
M
a
t
c
h
 
e
n
d
:
 
t
h
e
 
v
e
r
d
i
c
t
 
s
p
e
a
k
s
 
'
{
e
v
e
n
t
}
'
"
)
;
 
 
 
 
}
 
e
l
s
e
 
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
M
a
t
c
h
 
e
n
d
:
 
'
{
e
v
e
n
t
}
'
 
w
a
s
 
n
o
t
 
a
d
m
i
t
t
e
d
;
 
t
h
e
 
v
e
r
d
i
c
t
 
s
t
a
y
s
 
s
i
l
e
n
t
"
)
;
 
 
 
 
}
}
f
n
 
b
u
i
l
d
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
(
 
 
 
 
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
 
 
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
t
i
c
k
s
:
 
i
3
2
,
)
 
-
>
 
c
r
a
t
e
:
:
u
i
:
:
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
h
e
l
l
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
S
c
o
r
e
S
c
r
e
e
n
M
o
d
e
l
 
{
 
 
 
 
l
e
t
 
d
i
f
f
i
c
u
l
t
y
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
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
r
u
n
t
i
m
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
s
s
i
o
n
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
a
m
p
a
i
g
n
_
h
o
u
s
e
_
d
i
f
f
i
c
u
l
t
i
e
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
R
e
t
a
i
n
 
t
h
e
 
r
a
w
 
c
a
m
p
a
i
g
n
 
s
e
l
e
c
t
o
r
 
i
n
d
e
x
:
 
G
a
m
e
E
x
i
t
 
c
o
p
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
O
p
t
i
o
n
s
C
l
a
s
s
:
:
D
i
f
f
i
c
u
l
t
y
 
i
n
t
o
 
S
c
e
n
a
r
i
o
+
0
x
6
0
C
 
(
0
=
E
a
s
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
1
=
M
e
d
i
u
m
,
 
2
=
H
a
r
d
)
 
b
e
f
o
r
e
 
t
h
e
 
s
t
a
n
d
a
l
o
n
e
 
s
c
o
r
e
 
l
o
o
k
u
p
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
(
p
l
a
y
e
r
,
 
_
)
|
 
p
l
a
y
e
r
 
a
s
 
i
3
2
)
 
 
 
 
 
 
 
 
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
(
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
.
d
i
f
f
i
c
u
l
t
y
)
;
 
 
 
 
l
e
t
 
h
o
u
s
e
s
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
)
.
m
a
p
(
|
r
u
n
t
i
m
e
|
 
{
 
 
 
 
 
 
 
 
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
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
 
 
 
 
 
 
 
 
 
 
 
 
.
h
o
u
s
e
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
o
u
s
e
|
 
(
h
o
u
s
e
.
p
l
a
y
e
r
_
c
o
n
t
r
o
l
(
)
,
 
h
o
u
s
e
.
s
t
a
t
s
(
)
.
k
i
l
l
s
(
)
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
:
:
<
V
e
c
<
_
>
>
(
)
 
 
 
 
}
)
;
 
 
 
 
l
e
t
 
s
i
d
e
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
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
r
u
n
t
i
m
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
s
s
i
o
n
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
u
r
r
e
n
t
_
h
o
u
s
e
(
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
o
w
n
e
r
|
 
r
u
n
t
i
m
e
.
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
.
h
o
u
s
e
s
(
)
.
g
e
t
(
&
o
w
n
e
r
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
o
u
s
e
|
 
h
o
u
s
e
.
s
i
d
e
_
i
n
d
e
x
(
)
)
 
 
 
 
 
 
 
 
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
(
0
)
;
 
 
 
 
l
e
t
 
m
u
t
 
m
o
d
e
l
 
=
 
b
u
i
l
d
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
_
f
r
o
m
_
s
o
u
r
c
e
s
(
 
 
 
 
 
 
 
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
t
i
c
k
s
,
 
 
 
 
 
 
 
 
d
i
f
f
i
c
u
l
t
y
,
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
p
_
r
a
n
k
i
n
g
,
 
 
 
 
 
 
 
 
h
o
u
s
e
s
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
 
 
 
 
 
 
 
 
s
i
d
e
,
 
 
 
 
 
 
 
 
|
k
e
y
|
 
r
e
s
o
l
v
e
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
l
a
b
e
l
(
s
t
a
t
e
,
 
k
e
y
)
,
 
 
 
 
)
;
 
 
 
 
m
o
d
e
l
.
t
h
e
m
e
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
 
 
 
 
 
 
 
 
.
s
i
d
e
_
s
c
o
r
e
_
t
h
e
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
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
S
c
o
r
e
T
h
e
m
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
v
e
r
_
p
a
r
:
 
m
o
d
e
l
.
o
v
e
r
_
p
a
r
,
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
m
o
d
e
l
}
f
n
 
b
u
i
l
d
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
_
f
r
o
m
_
s
o
u
r
c
e
s
(
 
 
 
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
t
i
c
k
s
:
 
i
3
2
,
 
 
 
 
d
i
f
f
i
c
u
l
t
y
:
 
i
3
2
,
 
 
 
 
r
a
n
k
i
n
g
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
a
n
k
i
n
g
:
:
R
a
n
k
i
n
g
S
e
c
t
i
o
n
,
 
 
 
 
h
o
u
s
e
s
:
 
i
m
p
l
 
I
n
t
o
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
(
b
o
o
l
,
 
u
3
2
)
>
,
 
 
 
 
s
i
d
e
:
 
i
3
2
,
 
 
 
 
m
u
t
 
r
e
s
o
l
v
e
_
l
a
b
e
l
:
 
i
m
p
l
 
F
n
M
u
t
(
&
s
t
r
)
 
-
>
 
S
t
r
i
n
g
,
)
 
-
>
 
c
r
a
t
e
:
:
u
i
:
:
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
h
e
l
l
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
S
c
o
r
e
S
c
r
e
e
n
M
o
d
e
l
 
{
 
 
 
 
l
e
t
 
m
u
t
 
m
o
d
e
l
 
=
 
c
r
a
t
e
:
:
u
i
:
:
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
h
e
l
l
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
S
c
o
r
e
S
c
r
e
e
n
M
o
d
e
l
 
{
 
 
 
 
 
 
 
 
s
i
d
e
,
 
 
 
 
 
 
 
 
.
.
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
 
 
 
 
}
;
 
 
 
 
l
e
t
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
s
e
c
o
n
d
s
 
=
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
t
i
c
k
s
 
/
 
6
0
;
 
 
 
 
m
o
d
e
l
.
y
o
u
r
_
t
i
m
e
 
=
 
f
o
r
m
a
t
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
t
i
m
e
(
e
l
a
p
s
e
d
_
s
c
o
r
e
_
s
e
c
o
n
d
s
)
;
 
 
 
 
l
e
t
 
p
a
r
_
s
c
o
r
e
_
t
i
c
k
s
 
=
 
r
a
n
k
i
n
g
.
p
a
r
_
t
i
m
e
_
f
o
r
_
d
i
f
f
i
c
u
l
t
y
(
d
i
f
f
i
c
u
l
t
y
)
;
 
 
 
 
l
e
t
 
p
a
r
_
s
c
o
r
e
_
s
e
c
o
n
d
s
 
=
 
p
a
r
_
s
c
o
r
e
_
t
i
c
k
s
 
/
 
6
0
;
 
 
 
 
m
o
d
e
l
.
p
a
r
_
t
i
m
e
 
=
 
f
o
r
m
a
t
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
t
i
m
e
(
p
a
r
_
s
c
o
r
e
_
s
e
c
o
n
d
s
)
;
 
 
 
 
/
/
 
N
a
t
i
v
e
 
`
0
x
6
C
9
2
3
1
.
.
3
3
`
 
d
i
v
i
d
e
s
 
b
o
t
h
 
S
c
e
n
a
r
i
o
+
0
x
6
1
C
 
a
n
d
 
P
a
r
T
i
m
e
 
b
y
 
6
0
,
 
 
 
 
/
/
 
t
h
e
n
 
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
 
o
v
e
r
-
p
a
r
 
s
t
r
i
n
g
s
 
o
n
l
y
 
w
h
e
n
 
e
l
a
p
s
e
d
 
i
s
 
s
t
r
i
c
t
l
y
 
g
r
e
a
t
e
r
.
 
 
 
 
m
o
d
e
l
.
o
v
e
r
_
p
a
r
 
=
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
s
e
c
o
n
d
s
 
>
 
p
a
r
_
s
c
o
r
e
_
s
e
c
o
n
d
s
;
 
 
 
 
l
e
t
 
(
r
a
n
k
_
k
e
y
,
 
c
o
m
m
e
n
d
a
t
i
o
n
_
k
e
y
)
 
=
 
i
f
 
e
l
a
p
s
e
d
_
s
c
o
r
e
_
s
e
c
o
n
d
s
 
<
=
 
p
a
r
_
s
c
o
r
e
_
s
e
c
o
n
d
s
 
{
 
 
 
 
 
 
 
 
(
&
r
a
n
k
i
n
g
.
u
n
d
e
r
_
p
a
r
_
t
i
t
l
e
,
 
&
r
a
n
k
i
n
g
.
u
n
d
e
r
_
p
a
r
_
m
e
s
s
a
g
e
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
(
&
r
a
n
k
i
n
g
.
o
v
e
r
_
p
a
r
_
t
i
t
l
e
,
 
&
r
a
n
k
i
n
g
.
o
v
e
r
_
p
a
r
_
m
e
s
s
a
g
e
)
 
 
 
 
}
;
 
 
 
 
m
o
d
e
l
.
r
a
n
k
 
=
 
r
e
s
o
l
v
e
_
l
a
b
e
l
(
r
a
n
k
_
k
e
y
)
;
 
 
 
 
m
o
d
e
l
.
c
o
m
m
e
n
d
a
t
i
o
n
 
=
 
r
e
s
o
l
v
e
_
l
a
b
e
l
(
c
o
m
m
e
n
d
a
t
i
o
n
_
k
e
y
)
;
 
 
 
 
/
/
 
N
a
t
i
v
e
 
0
x
6
C
9
2
C
1
 
s
u
m
s
 
a
l
l
 
f
o
u
r
 
K
i
l
l
e
d
*
T
y
p
e
s
 
a
r
r
a
y
s
 
f
o
r
 
e
v
e
r
y
 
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
 
 
 
 
/
/
 
w
i
t
h
 
P
l
a
y
e
r
C
o
n
t
r
o
l
 
s
e
t
.
 
M
a
t
c
h
S
t
a
t
i
s
t
i
c
s
 
i
s
 
t
h
e
 
e
x
i
s
t
i
n
g
 
p
e
r
-
h
o
u
s
e
 
t
o
t
a
l
 
 
 
 
/
/
 
o
w
n
e
r
;
 
`
p
l
a
y
e
r
_
c
o
n
t
r
o
l
`
 
i
s
 
t
h
e
 
m
a
t
c
h
i
n
g
 
+
0
x
1
E
D
 
b
i
t
.
 
 
 
 
l
e
t
 
e
n
e
m
i
e
s
_
d
e
s
t
r
o
y
e
d
 
=
 
h
o
u
s
e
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
f
o
l
d
(
0
u
3
2
,
 
|
s
u
m
,
 
(
p
l
a
y
e
r
_
c
o
n
t
r
o
l
,
 
k
i
l
l
s
)
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
p
l
a
y
e
r
_
c
o
n
t
r
o
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
m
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
k
i
l
l
s
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
m
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
m
o
d
e
l
.
e
n
e
m
i
e
s
_
d
e
s
t
r
o
y
e
d
 
=
 
e
n
e
m
i
e
s
_
d
e
s
t
r
o
y
e
d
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
;
 
 
 
 
m
o
d
e
l
}
f
n
 
r
e
s
o
l
v
e
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
l
a
b
e
l
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
n
a
t
i
v
e
_
k
e
y
:
 
&
s
t
r
)
 
-
>
 
S
t
r
i
n
g
 
{
 
 
 
 
s
t
a
t
e
.
c
s
f
_
t
e
x
t
(
n
a
t
i
v
e
_
k
e
y
)
}
f
n
 
f
o
r
m
a
t
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
t
i
m
e
(
t
o
t
a
l
_
s
e
c
o
n
d
s
:
 
i
3
2
)
 
-
>
 
S
t
r
i
n
g
 
{
 
 
 
 
l
e
t
 
h
o
u
r
s
 
=
 
t
o
t
a
l
_
s
e
c
o
n
d
s
 
/
 
3
_
6
0
0
;
 
 
 
 
l
e
t
 
m
i
n
u
t
e
s
 
=
 
(
t
o
t
a
l
_
s
e
c
o
n
d
s
 
%
 
3
_
6
0
0
)
 
/
 
6
0
;
 
 
 
 
l
e
t
 
s
e
c
o
n
d
s
 
=
 
t
o
t
a
l
_
s
e
c
o
n
d
s
 
%
 
6
0
;
 
 
 
 
f
o
r
m
a
t
!
(
"
{
h
o
u
r
s
:
0
2
}
:
{
m
i
n
u
t
e
s
:
0
2
}
:
{
s
e
c
o
n
d
s
:
0
2
}
"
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
a
p
p
_
m
a
t
c
h
)
)
]
m
o
d
 
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
m
o
d
e
l
_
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
b
u
i
l
d
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
_
f
r
o
m
_
s
o
u
r
c
e
s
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
a
s
s
e
t
s
:
:
c
s
f
_
f
i
l
e
:
:
t
e
s
t
_
c
s
f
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
a
n
k
i
n
g
:
:
p
a
r
s
e
_
r
a
n
k
i
n
g
_
s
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
M
a
t
c
h
S
t
a
t
i
s
t
i
c
s
;
 
 
 
 
#
[
t
e
s
t
]
 
 
 
 
f
n
 
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
m
o
d
e
l
_
u
s
e
s
_
r
a
n
k
i
n
g
_
d
i
f
f
i
c
u
l
t
y
_
n
a
t
i
v
e
_
b
u
c
k
e
t
s
_
c
s
f
_
a
n
d
_
p
l
a
y
e
r
_
c
o
n
t
r
o
l
_
k
i
l
l
s
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
a
n
k
i
n
g
 
=
 
p
a
r
s
e
_
r
a
n
k
i
n
g
_
s
e
c
t
i
o
n
(
&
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
R
a
n
k
i
n
g
]
\
n
P
a
r
T
i
m
e
E
a
s
y
=
0
0
:
0
0
:
0
1
\
n
P
a
r
T
i
m
e
M
e
d
i
u
m
=
0
0
:
0
0
:
0
2
\
n
P
a
r
T
i
m
e
H
a
r
d
=
0
0
:
0
0
:
1
5
\
n
U
n
d
e
r
P
a
r
T
i
t
l
e
=
G
U
I
:
F
a
s
t
R
a
n
k
\
n
U
n
d
e
r
P
a
r
M
e
s
s
a
g
e
=
G
U
I
:
F
a
s
t
M
e
s
s
a
g
e
\
n
O
v
e
r
P
a
r
T
i
t
l
e
=
G
U
I
:
S
l
o
w
R
a
n
k
\
n
O
v
e
r
P
a
r
M
e
s
s
a
g
e
=
G
U
I
:
S
l
o
w
M
e
s
s
a
g
e
\
n
"
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
s
f
 
=
 
t
e
s
t
_
c
s
f
(
&
[
 
 
 
 
 
 
 
 
 
 
 
 
(
"
G
U
I
:
F
a
s
t
R
a
n
k
"
,
 
"
G
o
l
d
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
"
G
U
I
:
F
a
s
t
M
e
s
s
a
g
e
"
,
 
"
U
n
d
e
r
 
p
a
r
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
"
G
U
I
:
S
l
o
w
R
a
n
k
"
,
 
"
S
i
l
v
e
r
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
"
G
U
I
:
S
l
o
w
M
e
s
s
a
g
e
"
,
 
"
O
v
e
r
 
p
a
r
"
)
,
 
 
 
 
 
 
 
 
]
)
;
 
 
 
 
 
 
 
 
/
/
 
P
r
o
d
u
c
t
i
o
n
 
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
i
s
t
i
n
g
 
p
e
r
-
h
o
u
s
e
 
M
a
t
c
h
S
t
a
t
i
s
t
i
c
s
:
:
k
i
l
l
s
(
)
 
 
 
 
 
 
 
 
/
/
 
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
;
 
t
h
e
s
e
 
r
e
p
r
e
s
e
n
t
 
t
w
o
 
P
l
a
y
e
r
C
o
n
t
r
o
l
 
h
o
u
s
e
s
 
p
l
u
s
 
a
n
 
A
I
.
 
 
 
 
 
 
 
 
l
e
t
 
p
l
a
y
e
r
_
a
 
=
 
M
a
t
c
h
S
t
a
t
i
s
t
i
c
s
:
:
f
r
o
m
_
t
o
t
a
l
s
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
3
,
 
2
,
 
0
,
 
0
,
 
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
l
a
y
e
r
_
b
 
=
 
M
a
t
c
h
S
t
a
t
i
s
t
i
c
s
:
:
f
r
o
m
_
t
o
t
a
l
s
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
,
 
1
,
 
0
,
 
0
,
 
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
o
m
p
u
t
e
r
 
=
 
M
a
t
c
h
S
t
a
t
i
s
t
i
c
s
:
:
f
r
o
m
_
t
o
t
a
l
s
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
9
0
,
 
1
0
,
 
0
,
 
0
,
 
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
h
o
u
s
e
s
 
=
 
[
 
 
 
 
 
 
 
 
 
 
 
 
(
t
r
u
e
,
 
p
l
a
y
e
r
_
a
.
k
i
l
l
s
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
t
r
u
e
,
 
p
l
a
y
e
r
_
b
.
k
i
l
l
s
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
f
a
l
s
e
,
 
c
o
m
p
u
t
e
r
.
k
i
l
l
s
(
)
)
,
 
 
 
 
 
 
 
 
]
;
 
 
 
 
 
 
 
 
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
 
=
 
|
k
e
y
:
 
&
s
t
r
|
 
c
s
f
.
t
e
x
t
(
k
e
y
)
.
i
n
t
o
_
o
w
n
e
d
(
)
;
 
 
 
 
 
 
 
 
/
/
 
S
c
e
n
a
r
i
o
+
0
x
6
0
C
 
r
a
w
 
2
 
s
e
l
e
c
t
s
 
P
a
r
T
i
m
e
H
a
r
d
.
 
E
l
a
p
s
e
d
=
9
5
9
 
a
n
d
 
P
a
r
=
9
0
0
 
 
 
 
 
 
 
 
/
/
 
b
o
t
h
 
d
i
v
i
d
e
 
t
o
 
t
h
e
 
s
a
m
e
 
n
a
t
i
v
e
 
6
0
-
t
i
c
k
 
b
u
c
k
e
t
,
 
s
o
 
t
h
i
s
 
i
s
 
U
n
d
e
r
P
a
r
.
 
 
 
 
 
 
 
 
l
e
t
 
e
q
u
a
l
_
b
u
c
k
e
t
 
=
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
_
f
r
o
m
_
s
o
u
r
c
e
s
(
9
5
9
,
 
2
,
 
&
r
a
n
k
i
n
g
,
 
h
o
u
s
e
s
,
 
0
,
 
r
e
s
o
l
v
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
e
q
u
a
l
_
b
u
c
k
e
t
.
p
a
r
_
t
i
m
e
,
 
"
0
0
:
0
0
:
1
5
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
e
q
u
a
l
_
b
u
c
k
e
t
.
y
o
u
r
_
t
i
m
e
,
 
"
0
0
:
0
0
:
1
5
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
e
q
u
a
l
_
b
u
c
k
e
t
.
r
a
n
k
,
 
"
G
o
l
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
_
e
q
!
(
e
q
u
a
l
_
b
u
c
k
e
t
.
c
o
m
m
e
n
d
a
t
i
o
n
,
 
"
U
n
d
e
r
 
p
a
r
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
e
q
u
a
l
_
b
u
c
k
e
t
.
e
n
e
m
i
e
s
_
d
e
s
t
r
o
y
e
d
,
 
"
1
0
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
o
v
e
r
_
b
u
c
k
e
t
 
=
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
c
a
m
p
a
i
g
n
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
_
f
r
o
m
_
s
o
u
r
c
e
s
(
9
6
0
,
 
2
,
 
&
r
a
n
k
i
n
g
,
 
h
o
u
s
e
s
,
 
0
,
 
|
k
e
y
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
s
f
.
t
e
x
t
(
k
e
y
)
.
i
n
t
o
_
o
w
n
e
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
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
o
v
e
r
_
b
u
c
k
e
t
.
y
o
u
r
_
t
i
m
e
,
 
"
0
0
:
0
0
:
1
6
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
o
v
e
r
_
b
u
c
k
e
t
.
r
a
n
k
,
 
"
S
i
l
v
e
r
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
o
v
e
r
_
b
u
c
k
e
t
.
c
o
m
m
e
n
d
a
t
i
o
n
,
 
"
O
v
e
r
 
p
a
r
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
o
v
e
r
_
b
u
c
k
e
t
.
e
n
e
m
i
e
s
_
d
e
s
t
r
o
y
e
d
,
 
"
1
0
"
)
;
 
 
 
 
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
a
l
o
g
'
s
 
r
o
w
s
 
f
r
o
m
 
t
h
e
 
s
i
m
'
s
 
s
n
a
p
s
h
o
t
,
 
i
n
 
i
t
s
 
o
r
d
e
r
 
(
`
0
x
0
0
5
C
9
D
7
A
`
)
.
f
n
 
r
e
s
o
l
v
e
_
s
c
o
r
e
_
r
o
w
s
(
 
 
 
 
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
 
 
 
 
s
n
a
p
s
h
o
t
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
s
c
o
r
e
:
:
T
e
r
m
i
n
a
l
S
c
o
r
e
S
n
a
p
s
h
o
t
,
 
 
 
 
s
o
u
r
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
h
o
u
s
e
_
u
i
:
:
H
o
u
s
e
U
i
S
o
u
r
c
e
s
<
'
_
>
,
 
 
 
 
c
o
u
n
t
r
y
_
n
a
m
e
:
 
i
m
p
l
 
F
n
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
S
t
r
i
n
g
>
,
)
 
-
>
 
V
e
c
<
c
r
a
t
e
:
:
u
i
:
:
s
c
o
r
e
_
s
h
e
l
l
:
:
S
c
o
r
e
R
o
w
>
 
{
 
 
 
 
l
e
t
 
m
u
t
 
r
o
w
s
:
 
V
e
c
<
_
>
 
=
 
s
n
a
p
s
h
o
t
 
 
 
 
 
 
 
 
.
r
o
w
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
r
a
w
|
 
c
r
a
t
e
:
:
u
i
:
:
s
c
o
r
e
_
s
h
e
l
l
:
:
S
c
o
r
e
R
o
w
 
{
 
 
 
 
 
 
 
 
 
 
 
 
n
a
m
e
:
 
s
o
u
r
c
e
s
.
u
i
_
n
a
m
e
(
s
i
m
,
 
r
a
w
.
o
w
n
e
r
,
 
r
a
w
.
c
o
u
n
t
r
y
,
 
&
c
o
u
n
t
r
y
_
n
a
m
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
r
g
b
:
 
s
o
u
r
c
e
s
.
t
e
x
t
_
r
g
b
(
s
i
m
,
 
r
a
w
.
o
w
n
e
r
)
,
 
 
 
 
 
 
 
 
 
 
 
 
k
i
l
l
s
:
 
r
a
w
.
k
i
l
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
l
o
s
s
e
s
:
 
r
a
w
.
l
o
s
s
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
t
:
 
r
a
w
.
b
u
i
l
t
,
 
 
 
 
 
 
 
 
 
 
 
 
s
c
o
r
e
:
 
r
a
w
.
s
c
o
r
e
,
 
 
 
 
 
 
 
 
}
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
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
s
c
o
r
e
_
s
h
e
l
l
:
:
s
o
r
t
_
r
o
w
s
(
&
m
u
t
 
r
o
w
s
)
;
 
 
 
 
r
o
w
s
}
/
/
/
 
T
h
e
 
0
x
1
0
8
 
t
i
t
l
e
:
 
t
h
e
 
p
r
o
c
 
w
r
i
t
e
s
 
`
G
U
I
:
S
k
i
r
m
i
s
h
S
c
o
r
e
`
 
f
o
r
 
G
a
m
e
M
o
d
e
 
5
 
a
n
d
/
/
/
 
`
G
U
I
:
M
u
l
t
i
p
l
a
y
e
r
S
c
o
r
e
`
 
o
t
h
e
r
w
i
s
e
 
(
`
0
x
0
0
5
C
9
B
D
F
.
.
0
x
0
0
5
C
9
C
3
4
`
)
.
f
n
 
s
c
o
r
e
_
t
i
t
l
e
_
k
e
y
(
m
o
d
e
:
 
S
e
s
s
i
o
n
M
o
d
e
)
 
-
>
 
&
'
s
t
a
t
i
c
 
s
t
r
 
{
 
 
 
 
i
f
 
m
o
d
e
 
=
=
 
S
e
s
s
i
o
n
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
 
{
 
 
 
 
 
 
 
 
"
G
U
I
:
S
k
i
r
m
i
s
h
S
c
o
r
e
"
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
"
G
U
I
:
M
u
l
t
i
p
l
a
y
e
r
S
c
o
r
e
"
 
 
 
 
}
}
/
/
/
 
R
e
s
o
l
v
e
 
t
h
e
 
e
n
d
-
o
f
-
m
a
t
c
h
 
s
c
o
r
e
 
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
 
f
r
o
m
 
a
 
s
i
m
-
o
w
n
e
d
 
r
a
w
 
s
n
a
p
s
h
o
t
.
/
/
/
/
/
/
 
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
 
o
w
n
s
 
c
o
n
t
e
n
d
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
,
 
r
a
w
 
s
t
a
t
i
s
t
i
c
s
,
 
d
i
s
p
l
a
y
e
d
-
s
c
o
r
e
 
b
o
n
u
s
/
/
/
 
c
a
l
c
u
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
 
i
t
s
 
S
c
e
n
a
r
i
o
 
R
N
G
 
d
r
a
w
s
.
 
T
h
i
s
 
a
p
p
 
h
e
l
p
e
r
 
r
e
s
o
l
v
e
s
 
n
a
m
e
s
,
/
/
/
 
c
o
l
o
u
r
s
,
 
t
h
e
 
l
o
c
a
l
 
s
i
d
e
,
 
t
h
e
 
t
i
t
l
e
,
 
e
l
a
p
s
e
d
 
w
a
l
l
 
t
i
m
e
,
 
a
n
d
 
d
i
s
p
l
a
y
 
o
r
d
e
r
;
/
/
/
 
t
h
e
 
t
r
a
v
e
r
s
a
l
 
i
t
s
e
l
f
 
i
s
 
`
s
i
m
:
:
s
c
o
r
e
`
'
s
.
f
n
 
b
u
i
l
d
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
(
 
 
 
 
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
 
 
 
e
l
a
p
s
e
d
_
s
e
c
o
n
d
s
:
 
i
3
2
,
 
 
 
 
a
b
o
r
t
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
 
c
r
a
t
e
:
:
u
i
:
:
s
c
o
r
e
_
s
h
e
l
l
:
:
S
c
o
r
e
S
c
r
e
e
n
M
o
d
e
l
 
{
 
 
 
 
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
i
:
:
s
c
o
r
e
_
s
h
e
l
l
:
:
S
c
o
r
e
S
c
r
e
e
n
M
o
d
e
l
;
 
 
 
 
l
e
t
 
S
o
m
e
(
s
i
m
)
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
r
t
|
 
&
r
t
.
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
 
S
c
o
r
e
S
c
r
e
e
n
M
o
d
e
l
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
 
 
 
 
}
;
 
 
 
 
/
/
 
A
 
n
a
t
u
r
a
l
 
e
x
i
t
 
r
e
a
d
s
 
t
h
e
 
s
n
a
p
s
h
o
t
 
t
h
e
 
t
e
r
m
i
n
a
l
 
e
d
g
e
 
l
a
t
c
h
e
d
.
 
A
n
 
a
b
o
r
t
e
d
 
 
 
 
/
/
 
m
a
t
c
h
 
n
e
v
e
r
 
r
e
a
c
h
e
d
 
t
h
a
t
 
e
d
g
e
,
 
s
o
 
i
t
 
r
e
a
d
s
 
t
h
e
 
l
i
v
e
 
r
o
w
s
 
i
n
s
t
e
a
d
:
 
t
h
e
 
 
 
 
/
/
 
p
a
g
e
 
s
t
i
l
l
 
s
h
o
w
s
 
w
h
a
t
 
t
h
e
 
p
l
a
y
e
r
 
e
a
r
n
e
d
,
 
a
n
d
 
l
e
a
v
i
n
g
 
c
o
n
s
u
m
e
s
 
n
o
n
e
 
o
f
 
 
 
 
/
/
 
t
h
e
 
S
c
e
n
a
r
i
o
 
R
N
G
 
d
r
a
w
s
 
t
h
e
 
l
a
t
c
h
 
o
w
n
s
.
 
 
 
 
l
e
t
 
s
n
a
p
s
h
o
t
 
=
 
i
f
 
a
b
o
r
t
e
d
 
{
 
 
 
 
 
 
 
 
s
i
m
.
l
i
v
e
_
s
c
o
r
e
_
s
n
a
p
s
h
o
t
(
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
s
n
a
p
s
h
o
t
)
 
=
 
s
i
m
.
t
e
r
m
i
n
a
l
_
s
c
o
r
e
_
s
n
a
p
s
h
o
t
(
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
N
a
t
u
r
a
l
 
m
a
t
c
h
 
e
x
i
t
 
r
e
a
c
h
e
d
 
t
h
e
 
s
c
o
r
e
 
s
c
r
e
e
n
 
w
i
t
h
o
u
t
 
a
 
s
i
m
 
s
n
a
p
s
h
o
t
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
S
c
o
r
e
S
c
r
e
e
n
M
o
d
e
l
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
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
s
n
a
p
s
h
o
t
.
c
l
o
n
e
(
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
r
a
w
_
s
n
a
p
s
h
o
t
 
=
 
&
s
n
a
p
s
h
o
t
;
 
 
 
 
l
e
t
 
c
o
m
p
u
t
e
r
 
=
 
s
t
a
t
e
.
c
s
f
_
t
e
x
t
(
"
T
X
T
_
C
O
M
P
U
T
E
R
"
)
;
 
 
 
 
l
e
t
 
r
o
w
s
 
=
 
r
e
s
o
l
v
e
_
s
c
o
r
e
_
r
o
w
s
(
 
 
 
 
 
 
 
 
s
i
m
,
 
 
 
 
 
 
 
 
r
a
w
_
s
n
a
p
s
h
o
t
,
 
 
 
 
 
 
 
 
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
h
o
u
s
e
_
u
i
:
:
H
o
u
s
e
U
i
S
o
u
r
c
e
s
:
:
f
r
o
m
_
s
t
a
t
e
(
s
t
a
t
e
,
 
&
c
o
m
p
u
t
e
r
)
,
 
 
 
 
 
 
 
 
|
c
o
u
n
t
r
y
|
 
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
h
o
u
s
e
_
u
i
:
:
c
o
u
n
t
r
y
_
d
i
s
p
l
a
y
_
n
a
m
e
(
s
t
a
t
e
,
 
s
i
m
,
 
c
o
u
n
t
r
y
)
,
 
 
 
 
)
;
 
 
 
 
/
/
 
S
c
e
n
a
r
i
o
 
+
0
x
3
4
B
8
:
 
t
h
e
 
s
i
d
e
 
o
f
 
s
e
s
s
i
o
n
 
p
l
a
y
e
r
 
0
'
s
 
c
o
u
n
t
r
y
,
 
t
h
e
 
l
o
c
a
l
 
 
 
 
/
/
 
p
l
a
y
e
r
 
i
n
 
a
 
s
k
i
r
m
i
s
h
 
(
0
x
0
0
6
8
7
7
9
A
.
.
0
x
0
0
6
8
7
8
2
D
)
.
 
 
 
 
l
e
t
 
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
i
n
p
u
t
:
:
c
o
m
m
a
n
d
s
:
:
p
r
e
f
e
r
r
e
d
_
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
_
n
a
m
e
(
s
t
a
t
e
)
 
 
 
 
 
 
 
 
.
a
s
_
d
e
r
e
f
(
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
o
w
n
e
r
|
 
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
.
g
e
t
(
o
w
n
e
r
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
l
_
h
o
u
s
e
 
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
o
w
n
e
r
|
 
s
i
m
.
h
o
u
s
e
s
(
)
.
g
e
t
(
&
o
w
n
e
r
)
)
;
 
 
 
 
l
e
t
 
s
i
d
e
 
=
 
l
o
c
a
l
_
h
o
u
s
e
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
 
|
h
o
u
s
e
|
 
h
o
u
s
e
.
s
i
d
e
_
i
n
d
e
x
(
)
)
;
 
 
 
 
/
/
 
L
e
a
v
i
n
g
 
t
h
e
 
m
a
t
c
h
 
i
s
 
a
 
d
e
f
e
a
t
:
 
t
h
e
 
p
l
a
y
e
r
 
e
n
d
e
d
 
i
t
,
 
s
o
 
t
h
e
 
l
o
s
e
 
h
a
l
f
 
o
f
 
 
 
 
/
/
 
t
h
e
 
s
i
d
e
'
s
 
t
h
e
m
e
 
a
n
d
 
o
f
 
`
[
E
n
d
G
a
m
e
S
c
r
e
e
n
s
]
`
 
i
s
 
t
h
e
 
o
n
e
 
t
h
a
t
 
f
i
t
s
.
 
A
 
m
a
t
c
h
 
 
 
 
/
/
 
t
h
a
t
 
e
n
d
e
d
 
b
y
 
i
t
s
e
l
f
 
k
e
e
p
s
 
i
t
s
 
o
w
n
 
f
l
a
g
.
 
 
 
 
l
e
t
 
d
e
f
e
a
t
e
d
 
=
 
a
b
o
r
t
e
d
 
|
|
 
l
o
c
a
l
_
h
o
u
s
e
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
h
o
u
s
e
|
 
h
o
u
s
e
.
i
s
_
d
e
f
e
a
t
e
d
(
)
)
;
 
 
 
 
/
/
 
`
G
l
o
b
a
l
_
D
r
a
w
S
c
o
r
e
S
c
r
e
e
n
_
S
c
o
r
e
T
h
e
m
e
`
 
(
0
x
1
0
0
2
F
4
B
0
,
 
p
a
t
c
h
 
s
i
t
e
 
0
x
5
C
9
B
7
5
)
 
 
 
 
/
/
 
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
 
s
i
d
e
'
s
 
w
i
n
 
o
r
 
l
o
s
e
 
t
h
e
m
e
 
o
n
 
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
'
s
 
 
 
 
/
/
 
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
+
0
x
1
F
5
 
d
e
f
e
a
t
e
d
 
f
l
a
g
;
 
t
h
e
 
l
i
t
e
r
a
l
 
i
t
 
o
t
h
e
r
w
i
s
e
 
p
u
s
h
e
s
 
i
s
 
 
 
 
/
/
 
0
x
0
0
8
2
F
E
B
C
 
"
S
C
O
R
E
"
.
 
I
t
 
k
e
e
p
s
 
t
h
a
t
 
l
i
t
e
r
a
l
 
w
h
e
n
 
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
 
i
s
 
t
h
e
 
 
 
 
/
/
 
O
b
s
e
r
v
e
r
 
h
o
u
s
e
 
(
`
P
l
a
y
e
r
 
[
0
x
A
8
3
D
4
C
]
 
=
=
 
O
b
s
e
r
v
e
r
 
[
0
x
A
C
1
1
9
8
]
`
,
 
 
 
 
/
/
 
0
x
1
0
0
2
F
4
B
8
.
.
0
x
1
0
0
2
F
4
C
7
)
.
 
 
 
 
l
e
t
 
o
b
s
e
r
v
i
n
g
 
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
w
n
e
r
|
 
s
i
m
.
s
e
s
s
i
o
n
(
)
.
i
s
_
o
b
s
e
r
v
e
r
_
h
o
u
s
e
(
o
w
n
e
r
)
)
;
 
 
 
 
l
e
t
 
t
h
e
m
e
 
=
 
(
!
o
b
s
e
r
v
i
n
g
)
 
 
 
 
 
 
 
 
.
t
h
e
n
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
s
i
d
e
_
s
c
o
r
e
_
t
h
e
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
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
S
c
o
r
e
T
h
e
m
e
:
:
M
u
l
t
i
p
l
a
y
e
r
 
{
 
d
e
f
e
a
t
e
d
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
}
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
 
 
 
 
 
 
 
 
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
)
;
 
 
 
 
/
/
 
`
[
E
n
d
G
a
m
e
S
c
r
e
e
n
s
]
`
:
 
t
h
e
 
l
o
c
a
l
 
c
o
u
n
t
r
y
'
s
 
o
w
n
 
m
u
s
i
c
 
a
n
d
 
p
i
c
t
u
r
e
,
 
w
h
e
n
 
t
h
e
 
 
 
 
/
/
 
r
u
l
e
s
 
s
e
t
 
n
a
m
e
s
 
o
n
e
.
 
T
h
e
 
m
u
s
i
c
 
r
e
p
l
a
c
e
s
 
t
h
e
 
s
i
d
e
'
s
 
t
h
e
m
e
;
 
t
h
e
 
p
i
c
t
u
r
e
 
 
 
 
/
/
 
r
e
p
l
a
c
e
s
 
t
h
e
 
s
i
d
e
 
a
r
t
 
i
n
 
`
o
p
e
n
_
s
c
o
r
e
_
p
a
g
e
`
.
 
T
h
e
 
d
e
f
e
a
t
 
f
l
a
g
 
t
h
a
t
 
p
i
c
k
s
 
 
 
 
/
/
 
t
h
e
 
h
a
l
f
 
i
s
 
t
h
e
 
s
a
m
e
 
o
n
e
 
t
h
e
 
n
a
t
i
v
e
 
t
h
e
m
e
 
s
e
l
e
c
t
i
o
n
 
r
e
a
d
s
,
 
s
o
 
a
n
 
o
b
s
e
r
v
e
r
 
 
 
 
/
/
 
—
 
w
h
i
c
h
 
h
a
s
 
n
o
 
r
e
s
u
l
t
 
o
f
 
i
t
s
 
o
w
n
 
—
 
k
e
e
p
s
 
t
h
e
 
r
e
t
a
i
l
 
p
a
g
e
.
 
 
 
 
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
 
t
h
e
 
*
s
c
o
r
e
 
p
a
g
e
'
s
*
 
s
w
i
t
c
h
 
(
`
[
V
E
R
A
]
 
C
u
s
t
o
m
E
n
d
G
a
m
e
S
c
o
r
e
=
`
,
 
 
 
 
/
/
 
O
p
t
i
o
n
s
'
 
C
u
s
t
o
m
 
E
n
d
 
G
a
m
e
 
S
c
o
r
e
 
S
c
r
e
e
n
)
:
 
i
t
s
 
b
a
c
k
g
r
o
u
n
d
 
a
n
d
 
i
t
s
 
t
h
e
m
e
 
 
 
 
/
/
 
m
o
v
e
 
t
o
g
e
t
h
e
r
.
 
T
h
e
 
b
a
t
t
l
e
f
i
e
l
d
 
v
e
r
d
i
c
t
 
—
 
a
 
p
i
c
t
u
r
e
 
o
v
e
r
 
t
h
e
 
t
a
c
t
i
c
a
l
 
 
 
 
/
/
 
v
i
e
w
 
a
 
b
e
a
t
 
e
a
r
l
i
e
r
 
—
 
a
n
s
w
e
r
s
 
t
o
 
i
t
s
 
o
w
n
 
s
w
i
t
c
h
 
a
n
d
 
i
t
s
 
o
w
n
 
k
e
y
s
 
 
 
 
/
/
 
(
`
V
i
c
t
o
r
y
A
r
t
=
`
/
`
V
i
c
t
o
r
y
M
u
s
i
c
=
`
)
,
 
r
e
s
o
l
v
e
d
 
i
n
 
 
 
 
/
/
 
`
d
r
i
v
e
_
l
o
c
a
l
_
p
l
a
y
e
r
_
o
u
t
c
o
m
e
_
e
x
i
t
`
,
 
s
o
 
a
 
p
l
a
y
e
r
 
c
a
n
 
k
e
e
p
 
o
n
e
 
a
n
d
 
d
r
o
p
 
t
h
e
 
 
 
 
/
/
 
o
t
h
e
r
.
 
 
 
 
/
/
 
 
 
 
/
/
 
T
h
e
 
s
c
o
r
e
 
p
a
g
e
 
r
e
a
d
s
 
t
h
e
 
`
S
c
o
r
e
*
`
 
h
a
l
f
 
o
f
 
t
h
e
 
s
a
m
e
 
e
n
t
r
y
,
 
a
n
d
 
b
o
r
r
o
w
s
 
 
 
 
/
/
 
n
o
t
h
i
n
g
 
f
r
o
m
 
t
h
e
 
b
a
n
n
e
r
 
h
a
l
f
:
 
t
h
a
t
 
h
a
l
f
 
i
s
 
a
 
*
b
a
t
t
l
e
f
i
e
l
d
*
 
p
i
c
t
u
r
e
 
(
t
h
e
 
 
 
 
/
/
 
R
A
3
 
e
n
d
-
g
a
m
e
 
c
a
r
d
s
 
a
r
e
 
b
a
n
n
e
r
s
 
t
h
e
r
e
 
t
o
o
)
,
 
s
o
 
s
h
o
w
i
n
g
 
i
t
 
b
e
h
i
n
d
 
t
h
e
 
 
 
 
/
/
 
s
c
o
r
e
 
c
o
l
u
m
n
s
 
i
s
 
e
x
a
c
t
l
y
 
t
h
e
 
m
i
x
-
u
p
 
t
h
i
s
 
s
p
l
i
t
 
u
n
d
o
e
s
.
 
A
 
r
u
l
e
s
 
s
e
t
 
t
h
a
t
 
 
 
 
/
/
 
w
r
o
t
e
 
o
n
l
y
 
t
h
e
 
b
a
n
n
e
r
 
h
a
l
f
 
t
h
e
r
e
f
o
r
e
 
l
e
a
v
e
s
 
`
b
a
c
k
g
r
o
u
n
d
`
 
e
m
p
t
y
 
a
n
d
 
 
 
 
/
/
 
`
t
h
e
m
e
`
 
o
n
 
t
h
e
 
s
i
d
e
'
s
,
 
w
h
i
c
h
 
i
s
 
t
h
e
 
r
e
t
a
i
l
 
p
a
g
e
.
 
 
 
 
l
e
t
 
c
u
s
t
o
m
_
s
c
o
r
e
 
=
 
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
.
c
u
s
t
o
m
_
e
n
d
_
g
a
m
e
_
s
c
o
r
e
;
 
 
 
 
l
e
t
 
(
c
o
u
n
t
r
y
_
m
u
s
i
c
,
 
b
a
c
k
g
r
o
u
n
d
)
 
=
 
(
!
o
b
s
e
r
v
i
n
g
)
 
 
 
 
 
 
 
 
.
t
h
e
n
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
h
o
u
s
e
 
=
 
l
o
c
a
l
_
h
o
u
s
e
?
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
k
i
n
d
 
=
 
i
f
 
d
e
f
e
a
t
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
e
n
d
_
g
a
m
e
:
:
E
n
d
G
a
m
e
K
i
n
d
:
:
D
e
f
e
a
t
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
e
n
d
_
g
a
m
e
:
:
E
n
d
G
a
m
e
K
i
n
d
:
:
V
i
c
t
o
r
y
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
u
n
t
r
y
 
=
 
s
i
m
.
r
e
s
o
l
v
e
(
h
o
u
s
e
.
c
o
u
n
t
r
y
(
)
?
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
u
l
e
s
(
)
?
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
d
_
g
a
m
e
_
s
c
r
e
e
n
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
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
(
c
o
u
n
t
r
y
,
 
k
i
n
d
)
?
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
a
c
k
g
r
o
u
n
d
 
=
 
i
f
 
c
u
s
t
o
m
_
s
c
o
r
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
c
o
r
e
_
a
r
t
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
a
r
t
|
 
c
r
a
t
e
:
:
u
i
:
:
s
c
o
r
e
_
s
h
e
l
l
:
:
S
c
o
r
e
B
a
c
k
g
r
o
u
n
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
h
a
p
e
:
 
a
r
t
.
s
h
a
p
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
l
e
t
t
e
:
 
a
r
t
.
p
a
l
e
t
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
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
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
s
i
c
 
=
 
i
f
 
c
u
s
t
o
m
_
s
c
o
r
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
.
s
c
o
r
e
_
m
u
s
i
c
(
)
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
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
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
(
m
u
s
i
c
,
 
b
a
c
k
g
r
o
u
n
d
)
)
 
 
 
 
 
 
 
 
}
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
 
 
 
 
S
c
o
r
e
S
c
r
e
e
n
M
o
d
e
l
 
{
 
 
 
 
 
 
 
 
t
i
t
l
e
_
k
e
y
:
 
s
c
o
r
e
_
t
i
t
l
e
_
k
e
y
(
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
_
m
o
d
e
(
)
)
,
 
 
 
 
 
 
 
 
g
a
m
e
_
n
u
m
b
e
r
:
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
f
i
n
i
s
h
e
d
_
g
a
m
e
_
c
o
u
n
t
,
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
c
l
o
c
k
 
p
e
r
f
o
r
m
s
 
n
a
t
i
v
e
'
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
 
f
i
r
s
t
.
 
T
h
e
 
e
x
i
s
t
i
n
g
 
U
I
 
 
 
 
 
 
 
 
/
/
 
m
o
d
e
l
 
i
s
 
u
n
s
i
g
n
e
d
 
a
n
d
 
a
p
p
l
i
e
s
 
t
h
e
 
n
a
t
i
v
e
 
9
9
:
5
9
:
5
9
 
c
e
i
l
i
n
g
,
 
s
o
 
k
e
e
p
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
p
a
t
h
o
l
o
g
i
c
a
l
 
r
o
l
l
o
v
e
r
 
r
e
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
 
l
o
c
a
l
 
t
o
 
t
h
i
s
 
b
o
u
n
d
a
r
y
.
 
 
 
 
 
 
 
 
e
l
a
p
s
e
d
_
s
e
c
o
n
d
s
:
 
e
l
a
p
s
e
d
_
s
e
c
o
n
d
s
 
a
s
 
u
3
2
,
 
 
 
 
 
 
 
 
s
i
d
e
,
 
 
 
 
 
 
 
 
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
r
y
'
s
 
o
w
n
 
m
u
s
i
c
 
o
u
t
r
a
n
k
s
 
t
h
e
 
s
i
d
e
'
s
 
t
h
e
m
e
;
 
t
h
e
 
c
o
u
n
t
r
y
'
s
 
 
 
 
 
 
 
 
/
/
 
p
i
c
t
u
r
e
 
r
e
p
l
a
c
e
s
 
t
h
e
 
s
i
d
e
 
a
r
t
 
i
n
 
`
o
p
e
n
_
s
c
o
r
e
_
p
a
g
e
`
.
 
 
 
 
 
 
 
 
t
h
e
m
e
:
 
c
o
u
n
t
r
y
_
m
u
s
i
c
.
o
r
(
t
h
e
m
e
)
,
 
 
 
 
 
 
 
 
b
a
c
k
g
r
o
u
n
d
,
 
 
 
 
 
 
 
 
r
o
w
s
,
 
 
 
 
}
}
/
/
/
 
T
h
e
 
s
c
o
r
e
 
p
a
g
e
 
f
o
r
 
a
 
m
a
t
c
h
 
t
h
e
 
p
l
a
y
e
r
 
l
e
f
t
 
o
n
 
p
u
r
p
o
s
e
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
 
r
e
t
u
r
n
s
 
t
o
 
t
h
e
 
s
h
e
l
l
;
 
t
h
e
 
s
c
o
r
e
 
a
 
s
k
i
r
m
i
s
h
 
h
a
s
 
e
a
r
n
e
d
 
u
p
 
t
o
 
t
h
a
t
/
/
/
 
p
o
i
n
t
 
i
s
 
s
t
i
l
l
 
m
e
a
n
i
n
g
f
u
l
,
 
a
n
d
 
t
h
e
 
g
a
m
e
s
 
t
h
i
s
 
m
o
d
e
 
f
o
l
l
o
w
s
 
(
R
A
3
,
 
S
C
2
,
 
A
o
E
2
)
/
/
/
 
s
h
o
w
 
i
t
 
a
f
t
e
r
 
a
 
r
e
s
i
g
n
.
 
T
h
e
 
r
o
w
s
 
c
o
m
e
 
f
r
o
m
 
[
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
l
i
v
e
_
s
c
o
r
e
_
s
n
a
p
s
h
o
t
`
]
/
/
/
 
—
 
t
h
e
 
r
a
w
 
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
 
s
u
r
v
i
v
o
r
 
b
o
n
u
s
 
—
 
b
e
c
a
u
s
e
 
a
n
 
a
b
a
n
d
o
n
e
d
 
m
a
t
c
h
 
h
a
s
 
n
o
/
/
/
 
t
e
r
m
i
n
a
l
 
e
d
g
e
 
t
o
 
l
a
t
c
h
 
a
n
d
 
l
e
a
v
i
n
g
 
m
u
s
t
 
n
o
t
 
a
d
v
a
n
c
e
 
t
h
e
 
S
c
e
n
a
r
i
o
 
R
N
G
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
u
i
l
d
_
a
b
o
r
t
e
d
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
(
 
 
 
 
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
 
 
 
e
l
a
p
s
e
d
_
s
e
c
o
n
d
s
:
 
i
3
2
,
)
 
-
>
 
c
r
a
t
e
:
:
u
i
:
:
s
c
o
r
e
_
s
h
e
l
l
:
:
S
c
o
r
e
S
c
r
e
e
n
M
o
d
e
l
 
{
 
 
 
 
b
u
i
l
d
_
s
c
o
r
e
_
s
c
r
e
e
n
_
m
o
d
e
l
(
s
t
a
t
e
,
 
e
l
a
p
s
e
d
_
s
e
c
o
n
d
s
,
 
t
r
u
e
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
e
n
u
m
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
 
{
 
 
 
 
W
a
l
l
C
l
o
c
k
 
{
 
n
o
w
_
m
s
:
 
u
6
4
 
}
,
 
 
 
 
E
x
a
c
t
O
n
e
S
t
e
p
,
}
/
/
/
 
A
p
p
-
l
o
c
a
l
 
e
v
i
d
e
n
c
e
 
t
h
a
t
 
o
n
e
 
t
a
c
t
i
c
a
l
 
d
i
a
g
n
o
s
t
i
c
 
p
u
m
p
 
a
d
v
a
n
c
e
d
 
e
x
a
c
t
l
y
 
o
n
e
/
/
/
 
g
a
m
e
p
l
a
y
 
f
r
a
m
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
,
 
s
e
r
d
e
:
:
S
e
r
i
a
l
i
z
e
,
 
s
e
r
d
e
:
:
D
e
s
e
r
i
a
l
i
z
e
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
 
E
x
a
c
t
S
t
e
p
R
e
c
e
i
p
t
 
{
 
 
 
 
p
u
b
 
t
i
c
k
_
b
e
f
o
r
e
:
 
u
6
4
,
 
 
 
 
p
u
b
 
t
i
c
k
_
a
f
t
e
r
:
 
u
6
4
,
 
 
 
 
p
u
b
 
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
_
b
e
f
o
r
e
:
 
u
3
2
,
 
 
 
 
p
u
b
 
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
_
a
f
t
e
r
:
 
u
3
2
,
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
,
 
t
h
i
s
e
r
r
o
r
:
:
E
r
r
o
r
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
 
e
n
u
m
 
E
x
a
c
t
S
t
e
p
E
r
r
o
r
 
{
 
 
 
 
#
[
e
r
r
o
r
(
 
 
 
 
 
 
 
 
"
e
x
a
c
t
 
t
a
c
t
i
c
a
l
 
s
t
e
p
 
r
e
q
u
i
r
e
s
 
a
n
 
a
c
c
e
p
t
e
d
 
m
a
t
c
h
,
 
i
n
s
t
a
l
l
e
d
 
c
a
m
p
a
i
g
n
 
o
r
 
c
o
m
m
i
t
t
e
d
 
s
a
v
e
d
 
w
o
r
l
d
"
 
 
 
 
)
]
 
 
 
 
M
i
s
s
i
n
g
A
d
m
i
t
t
e
d
W
o
r
l
d
,
 
 
 
 
#
[
e
r
r
o
r
(
"
e
x
a
c
t
 
t
a
c
t
i
c
a
l
 
s
t
e
p
 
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
 
I
n
G
a
m
e
 
s
c
r
e
e
n
"
)
]
 
 
 
 
S
c
r
e
e
n
N
o
t
I
n
G
a
m
e
,
 
 
 
 
#
[
e
r
r
o
r
(
"
e
x
a
c
t
 
t
a
c
t
i
c
a
l
 
s
t
e
p
 
r
e
q
u
i
r
e
s
 
a
 
l
i
v
e
 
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
"
)
]
 
 
 
 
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
M
i
s
s
i
n
g
,
 
 
 
 
#
[
e
r
r
o
r
(
"
e
x
a
c
t
 
t
a
c
t
i
c
a
l
 
s
t
e
p
 
a
d
v
a
n
c
e
d
 
{
a
c
t
u
a
l
}
 
t
i
c
k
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
 
e
x
a
c
t
l
y
 
o
n
e
"
)
]
 
 
 
 
T
i
c
k
D
e
l
t
a
 
{
 
a
c
t
u
a
l
:
 
u
6
4
 
}
,
 
 
 
 
#
[
e
r
r
o
r
(
"
e
x
a
c
t
 
t
a
c
t
i
c
a
l
 
s
t
e
p
 
a
d
v
a
n
c
e
d
 
g
a
m
e
p
l
a
y
 
f
r
a
m
e
 
b
y
 
{
a
c
t
u
a
l
}
 
i
n
s
t
e
a
d
 
o
f
 
e
x
a
c
t
l
y
 
o
n
e
"
)
]
 
 
 
 
F
r
a
m
e
D
e
l
t
a
 
{
 
a
c
t
u
a
l
:
 
u
3
2
 
}
,
}
/
/
/
 
O
n
e
 
`
A
u
d
i
o
S
y
s
t
e
m
:
:
P
u
m
p
 
@
 
0
x
0
0
4
0
6
F
7
0
`
 
s
e
r
v
i
c
e
 
p
a
s
s
.
 
I
t
 
r
u
n
s
 
o
n
c
e
 
p
e
r
 
p
a
s
s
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
e
l
l
,
 
m
e
n
u
,
 
w
a
i
t
 
a
n
d
 
n
e
t
w
o
r
k
 
p
a
t
h
s
,
 
a
n
d
 
a
t
 
M
a
i
n
_
T
i
c
k
'
s
 
o
w
n
 
p
o
i
n
t
s
/
/
/
 
i
n
 
a
 
r
u
n
n
i
n
g
 
o
f
f
l
i
n
e
 
m
a
t
c
h
 
(
[
`
m
a
i
n
_
t
i
c
k
_
o
w
n
s
_
a
u
d
i
o
_
p
u
m
p
`
]
)
.
/
/
/
/
/
/
 
N
a
t
i
v
e
 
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
 
p
u
m
p
 
f
r
o
m
 
`
N
e
t
w
o
r
k
_
S
e
r
v
i
c
e
L
o
o
p
 
@
 
0
x
0
0
4
8
D
0
8
0
`
,
 
n
o
t
 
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
 
g
a
m
e
 
f
r
a
m
e
,
 
s
o
 
`
S
o
u
n
d
S
y
s
t
e
m
:
:
U
p
d
a
t
e
T
i
c
k
 
@
 
0
x
0
0
4
0
4
1
D
0
`
 
k
e
e
p
s
 
r
e
a
p
i
n
g
/
/
/
 
f
i
n
i
s
h
e
d
 
e
v
e
n
t
s
,
 
e
n
f
o
r
c
i
n
g
 
`
L
i
m
i
t
=
`
,
 
r
a
n
k
i
n
g
 
a
n
d
 
s
e
r
v
i
c
i
n
g
 
t
h
e
 
E
V
A
 
q
u
e
u
e
/
/
/
 
d
u
r
i
n
g
 
a
 
p
a
u
s
e
,
 
a
n
 
o
p
e
n
 
m
e
n
u
,
 
a
 
m
o
d
a
l
 
d
i
a
l
o
g
 
a
n
d
 
a
 
l
o
a
d
i
n
g
 
s
c
r
e
e
n
.
 
T
h
e
/
/
/
 
`
>
 
3
3
 
m
s
`
 
g
a
t
e
 
l
i
v
e
s
 
i
n
s
i
d
e
 
`
S
f
x
P
l
a
y
e
r
:
:
p
u
m
p
`
,
 
a
s
 
i
t
 
d
o
e
s
 
i
n
 
n
a
t
i
v
e
.
 
T
h
e
/
/
/
 
E
V
A
 
*
d
e
q
u
e
u
e
*
 
i
s
 
t
h
e
 
o
n
e
 
p
a
r
t
 
a
 
p
a
u
s
e
 
d
o
e
s
 
s
t
o
p
:
 
`
V
o
x
C
l
a
s
s
:
:
P
l
a
y
N
e
x
t
Q
u
e
u
e
d
/
/
/
 
@
 
0
x
0
0
7
5
2
7
8
0
`
 
g
a
t
e
s
 
i
t
s
 
w
h
o
l
e
 
b
o
d
y
 
o
n
 
`
D
A
T
_
0
0
b
1
d
4
2
8
 
=
=
 
0
`
,
 
w
h
i
c
h
/
/
/
 
`
V
o
x
C
l
a
s
s
:
:
P
a
u
s
e
E
V
A
 
@
 
0
x
0
0
7
5
3
5
B
0
`
 
r
a
i
s
e
s
.
/
/
/
/
/
/
 
P
a
u
s
e
 
i
s
 
t
h
e
 
e
x
p
l
i
c
i
t
 
`
G
a
m
e
P
a
u
s
e
:
:
E
n
t
e
r
 
@
 
0
x
0
0
4
0
6
F
0
0
`
 
p
a
t
h
:
 
s
u
s
p
e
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
 
e
v
e
n
t
,
 
s
t
o
p
 
t
h
e
 
p
l
a
y
i
n
g
 
c
h
a
n
n
e
l
s
,
 
a
n
d
 
p
a
u
s
e
 
t
h
e
 
E
V
A
/
s
p
e
e
c
h
 
s
t
r
e
a
m
.
/
/
/
/
/
/
 
`
M
a
t
c
h
S
t
a
t
e
:
:
p
a
u
s
e
d
`
 
i
n
c
l
u
d
e
s
 
V
E
R
A
'
s
 
i
n
-
g
a
m
e
-
m
e
n
u
 
s
t
a
t
e
,
 
t
h
e
 
d
e
v
e
l
o
p
e
r
/
/
/
 
p
a
u
s
e
 
a
n
d
 
t
h
e
 
s
y
n
c
h
r
o
n
i
z
e
d
 
o
n
l
i
n
e
 
p
a
u
s
e
.
 
T
h
e
 
m
e
n
u
 
u
s
e
s
 
g
a
m
e
m
d
'
s
 
p
a
u
s
e
:
/
/
/
 
`
S
t
a
t
e
_
M
a
c
h
i
n
e
 
@
 
0
x
0
0
4
8
C
8
B
0
`
 
b
r
a
c
k
e
t
s
 
i
t
s
 
e
n
t
i
r
e
/
/
/
 
d
i
a
l
o
g
 
s
w
i
t
c
h
 
—
 
c
a
s
e
 
5
 
`
O
p
t
i
o
n
s
C
l
a
s
s
:
:
S
h
o
w
I
n
G
a
m
e
D
i
a
l
o
g
`
,
 
c
a
s
e
 
8
/
/
/
 
`
S
h
o
w
_
D
i
p
l
o
m
a
c
y
_
M
e
n
u
`
,
 
c
a
s
e
 
9
 
`
S
c
e
n
a
r
i
o
C
l
a
s
s
:
:
S
h
o
w
M
i
s
s
i
o
n
R
e
s
t
a
t
e
B
r
i
e
f
i
n
g
`
/
/
/
 
—
 
b
e
t
w
e
e
n
 
`
S
t
a
t
e
M
a
c
h
i
n
e
:
:
E
n
t
e
r
P
a
u
s
e
 
@
 
0
x
0
0
6
8
3
E
B
0
`
,
 
w
h
o
s
e
 
f
i
r
s
t
 
s
t
a
t
e
m
e
n
t
/
/
/
 
i
s
 
`
G
a
m
e
P
a
u
s
e
:
:
E
n
t
e
r
`
,
 
a
n
d
 
`
S
t
a
t
e
M
a
c
h
i
n
e
:
:
E
x
i
t
P
a
u
s
e
 
@
 
0
x
0
0
6
8
3
F
B
0
`
,
 
w
h
o
s
e
/
/
/
 
l
a
s
t
 
i
s
 
`
G
a
m
e
P
a
u
s
e
:
:
E
x
i
t
`
.
 
`
g
e
t
_
f
u
n
c
t
i
o
n
_
c
a
l
l
e
r
s
`
 
o
n
 
`
0
x
0
0
6
8
3
E
B
0
`
 
r
e
t
u
r
n
s
/
/
/
 
o
n
l
y
 
`
S
t
a
t
e
_
M
a
c
h
i
n
e
`
,
 
a
n
d
 
o
n
 
`
0
x
0
0
4
0
6
F
0
0
`
 
o
n
l
y
 
t
h
a
t
 
p
a
t
h
 
p
l
u
s
/
/
/
 
`
S
c
e
n
a
r
i
o
P
a
u
s
e
:
:
E
n
t
e
r
 
@
 
0
x
0
0
6
8
4
0
6
0
`
 
(
t
h
e
 
n
u
k
e
-
f
l
a
s
h
 
/
 
i
n
-
g
a
m
e
-
m
o
v
i
e
 
/
/
/
/
 
t
r
i
g
g
e
r
 
r
o
u
t
e
,
 
n
o
t
 
a
 
m
e
n
u
)
.
/
/
/
/
/
/
 
S
o
 
o
p
e
n
i
n
g
 
t
h
e
 
i
n
-
g
a
m
e
 
m
e
n
u
 
i
n
 
g
a
m
e
m
d
 
i
s
 
a
 
f
u
l
l
 
g
a
m
e
 
p
a
u
s
e
:
 
t
h
e
 
S
F
X
/
/
/
 
c
h
a
n
n
e
l
s
 
s
t
o
p
 
a
n
d
 
t
h
e
 
E
V
A
 
s
t
r
e
a
m
 
i
s
 
c
u
t
 
m
i
d
-
w
o
r
d
.
 
P
a
s
s
i
n
g
 
`
p
a
u
s
e
d
`
/
/
/
 
s
t
r
a
i
g
h
t
 
i
n
t
o
 
`
s
e
t
_
p
a
u
s
e
d
`
 
i
s
 
t
h
e
 
c
o
r
r
e
c
t
 
b
e
h
a
v
i
o
u
r
 
—
 
d
o
 
*
*
n
o
t
*
*
 
a
d
d
 
a
/
/
/
 
"
m
e
n
u
 
o
p
e
n
 
i
s
 
n
o
t
 
r
e
a
l
l
y
 
a
 
p
a
u
s
e
"
 
c
a
r
v
e
-
o
u
t
 
h
e
r
e
;
 
t
h
a
t
 
w
o
u
l
d
 
b
e
 
a
/
/
/
 
r
e
g
r
e
s
s
i
o
n
 
a
g
a
i
n
s
t
 
t
h
e
 
b
i
n
a
r
y
.
/
/
/
/
/
/
 
M
o
v
i
e
s
 
a
r
e
 
s
e
p
a
r
a
t
e
 
o
w
n
e
r
s
:
 
e
v
e
r
y
 
m
o
v
i
e
 
t
a
k
e
s
 
t
h
e
 
h
o
l
d
 
o
f
/
/
/
 
`
A
u
d
i
o
_
_
P
a
u
s
e
F
o
r
M
o
v
i
e
 
@
 
0
x
0
0
5
B
F
5
8
0
`
 
(
g
u
a
r
d
 
`
0
x
0
0
A
B
F
3
5
C
`
:
 
E
V
A
 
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
t
r
e
a
m
 
p
l
a
y
e
r
s
 
p
a
u
s
e
,
 
t
h
e
 
m
a
s
t
e
r
s
 
h
a
l
v
e
)
,
 
a
n
d
 
o
n
l
y
 
f
u
l
l
-
s
c
r
e
e
n
/
/
/
 
`
P
l
a
y
_
M
o
v
i
e
 
@
 
0
x
0
0
5
B
E
D
4
0
`
 
a
l
s
o
 
s
u
s
p
e
n
d
s
 
t
h
e
 
s
o
u
n
d
 
e
v
e
n
t
s
 
(
`
0
x
0
0
4
0
6
E
A
0
`
,
/
/
/
 
r
e
s
u
m
e
d
 
b
y
 
`
0
x
0
0
4
0
6
E
C
0
`
)
.
 
T
h
e
 
m
o
v
i
e
 
r
o
u
t
e
s
 
a
p
p
l
y
 
b
o
t
h
 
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
 
`
A
p
p
A
u
d
i
o
R
u
n
t
i
m
e
`
;
 
t
h
e
 
S
F
X
 
p
l
a
y
e
r
 
c
o
m
b
i
n
e
s
 
t
h
e
i
r
 
r
e
a
s
o
n
s
 
w
i
t
h
 
t
h
i
s
 
p
a
u
s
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
 
p
u
m
p
_
a
u
d
i
o
_
s
e
r
v
i
c
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
n
o
w
_
m
s
:
 
u
6
4
)
 
{
 
 
 
 
/
/
 
`
P
l
a
y
_
M
o
v
i
e
 
@
 
0
x
0
0
5
B
E
D
4
0
`
'
s
 
B
i
n
k
 
l
o
o
p
 
(
`
0
x
0
0
4
3
2
C
7
0
`
)
 
n
e
v
e
r
 
r
e
a
c
h
e
s
 
 
 
 
/
/
 
`
N
e
t
w
o
r
k
_
S
e
r
v
i
c
e
L
o
o
p
`
,
 
s
o
 
a
 
f
u
l
l
-
s
c
r
e
e
n
 
m
o
v
i
e
 
r
u
n
s
 
n
o
 
p
u
m
p
:
 
T
h
e
m
e
 
A
I
 
 
 
 
/
/
 
d
o
e
s
 
n
o
t
 
m
o
v
e
 
o
n
 
p
a
s
t
 
t
h
e
 
h
e
l
d
 
s
o
n
g
,
 
a
n
d
 
o
n
l
y
 
t
h
e
 
o
u
t
p
u
t
s
 
r
u
n
.
 
 
 
 
i
f
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
f
u
l
l
s
c
r
e
e
n
_
m
o
v
i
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
 
{
 
 
 
 
 
 
 
 
s
e
r
v
i
c
e
_
a
u
d
i
o
_
o
u
t
p
u
t
s
(
s
t
a
t
e
,
 
n
o
w
_
m
s
)
;
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
}
 
 
 
 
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
i
m
:
:
r
e
f
r
e
s
h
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
_
s
o
u
n
d
_
g
a
i
n
s
(
s
t
a
t
e
)
;
 
 
 
 
/
/
 
T
h
e
 
p
r
o
c
e
s
s
 
a
u
d
i
o
 
s
e
r
v
i
c
e
 
r
e
m
a
i
n
s
 
l
i
v
e
 
w
h
i
l
e
 
t
h
e
 
l
o
a
d
i
n
g
 
j
o
b
 
h
o
l
d
s
 
t
h
e
 
 
 
 
/
/
 
a
s
s
e
t
-
m
a
n
a
g
e
r
 
l
e
a
s
e
.
 
R
e
t
a
i
n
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
 
s
t
i
l
l
 
o
w
n
 
M
a
i
n
 
o
n
 
t
h
e
 
s
h
e
l
l
;
 
 
 
 
/
/
 
o
n
l
y
 
t
h
e
 
p
r
o
c
e
s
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
 
f
i
r
s
t
 
s
c
e
n
a
r
i
o
 
u
s
e
s
 
t
h
e
 
f
r
o
n
t
e
n
d
 
c
u
r
s
o
r
.
 
 
 
 
/
/
F
u
l
l
-
s
c
r
e
e
n
5
B
E
D
4
0
 
a
c
q
u
i
r
e
s
 
i
t
s
 
o
w
n
 
s
h
a
r
e
d
 
m
o
v
i
e
 
h
o
l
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
l
y
.
 
 
 
 
/
/
I
t
 
d
o
e
s
 
n
o
t
 
a
l
s
o
 
c
a
l
l
 
t
h
e
 
s
c
e
n
a
r
i
o
/
m
e
n
u
 
p
a
u
s
e
 
p
a
t
h
6
8
4
1
4
0
.
 
 
 
 
l
e
t
 
p
a
u
s
e
d
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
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
_
p
a
u
s
e
d
(
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
r
e
e
n
)
;
 
 
 
 
l
e
t
 
a
s
s
e
t
s
 
=
 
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
l
o
a
d
i
n
g
:
:
p
u
m
p
:
:
a
u
d
i
o
_
s
e
r
v
i
c
e
_
a
s
s
e
t
_
m
a
n
a
g
e
r
(
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
,
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
l
o
a
d
i
n
g
_
s
e
s
s
i
o
n
.
a
s
_
r
e
f
(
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
 
m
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
a
p
p
:
:
s
t
a
t
e
:
:
p
r
o
c
e
s
s
_
m
a
i
n
_
d
r
a
w
s
(
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
f
r
o
n
t
e
n
d
_
m
a
i
n
_
r
n
g
)
;
 
 
 
 
s
t
a
t
e
.
a
u
d
i
o
.
s
e
r
v
i
c
e
_
a
u
d
i
o
(
 
 
 
 
 
 
 
 
n
o
w
_
m
s
,
 
 
 
 
 
 
 
 
p
a
u
s
e
d
,
 
 
 
 
 
 
 
 
a
s
s
e
t
s
,
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
a
u
d
i
o
_
c
a
t
a
l
o
g
(
)
,
 
 
 
 
 
 
 
 
&
m
u
t
 
m
a
i
n
,
 
 
 
 
)
;
}
/
/
/
 
T
h
e
 
p
e
r
-
p
a
s
s
 
a
u
d
i
o
 
w
o
r
k
 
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
 
p
u
m
p
,
 
f
o
r
 
t
h
e
 
p
a
s
s
e
s
 
w
h
o
s
e
 
p
u
m
p
 
b
e
l
o
n
g
s
/
/
/
 
t
o
 
M
a
i
n
_
T
i
c
k
:
 
t
h
e
 
p
a
u
s
e
 
s
t
a
t
e
,
 
t
h
e
 
m
a
s
t
e
r
 
f
a
d
e
s
 
a
n
d
 
t
h
e
 
d
e
v
i
c
e
 
q
u
e
u
e
s
.
/
/
/
 
N
a
t
i
v
e
 
a
p
p
l
i
e
s
 
t
h
e
 
p
a
u
s
e
 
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
l
y
 
(
`
G
a
m
e
P
a
u
s
e
:
:
E
n
t
e
r
 
@
 
0
x
0
0
4
0
6
F
0
0
`
 
/
/
/
/
 
`
E
x
i
t
`
)
 
a
n
d
 
t
i
c
k
s
 
t
h
e
 
m
a
s
t
e
r
 
I
n
t
e
r
p
G
r
o
u
p
s
 
o
n
 
i
t
s
 
o
w
n
 
a
u
d
i
o
 
t
h
r
e
a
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
4
0
9
5
B
0
`
)
,
 
n
e
i
t
h
e
r
 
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
 
p
u
m
p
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
r
v
i
c
e
_
a
u
d
i
o
_
o
u
t
p
u
t
s
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
n
o
w
_
m
s
:
 
u
6
4
)
 
{
 
 
 
 
l
e
t
 
p
a
u
s
e
d
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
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
_
p
a
u
s
e
d
(
&
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
r
e
e
n
)
;
 
 
 
 
s
t
a
t
e
.
a
u
d
i
o
.
s
e
r
v
i
c
e
_
a
u
d
i
o
_
o
u
t
p
u
t
s
(
n
o
w
_
m
s
,
 
p
a
u
s
e
d
)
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
 
t
h
i
s
 
p
a
s
s
'
s
 
a
u
d
i
o
 
p
u
m
p
 
b
e
l
o
n
g
s
 
t
o
 
M
a
i
n
_
T
i
c
k
.
 
I
n
 
c
a
m
p
a
i
g
n
 
a
n
d
/
/
/
 
s
k
i
r
m
i
s
h
 
(
`
g
_
G
a
m
e
M
o
d
e
`
 
0
 
a
n
d
 
5
)
 
`
M
a
i
n
:
:
T
h
r
o
t
t
l
e
F
r
a
m
e
 
@
 
0
x
0
0
5
5
E
1
6
0
`
 
o
n
l
y
/
/
/
 
s
l
e
e
p
s
,
 
s
o
 
`
N
e
t
w
o
r
k
_
S
e
r
v
i
c
e
L
o
o
p
 
@
 
0
x
0
0
4
8
D
0
8
0
`
,
 
a
n
d
 
w
i
t
h
 
i
t
/
/
/
 
`
A
u
d
i
o
S
y
s
t
e
m
:
:
P
u
m
p
`
,
 
r
u
n
s
 
o
n
c
e
 
p
e
r
 
`
M
a
i
n
_
T
i
c
k
 
@
 
0
x
0
0
5
5
D
3
6
0
`
:
 
a
f
t
e
r
 
L
o
g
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
5
5
D
E
4
A
`
)
 
o
r
 
o
n
 
t
h
e
 
s
c
e
n
a
r
i
o
-
p
a
u
s
e
 
p
a
t
h
 
(
`
0
x
0
0
5
5
D
8
3
5
`
)
.
 
A
n
 
o
f
f
l
i
n
e
/
/
/
 
w
i
n
d
o
w
 
p
a
r
k
e
d
 
b
y
 
f
o
c
u
s
 
l
o
s
s
 
(
`
0
x
0
0
5
5
D
3
9
B
.
.
0
x
0
0
5
5
D
3
A
E
`
:
 
`
S
l
e
e
p
(
5
0
0
)
`
 
a
n
d
/
/
/
 
t
h
e
 
W
i
n
3
2
 
m
e
s
s
a
g
e
 
p
u
m
p
 
`
0
x
0
0
5
D
4
D
5
0
`
)
 
r
u
n
s
 
n
e
i
t
h
e
r
,
 
s
o
 
i
t
 
i
s
 
n
o
t
 
p
u
m
p
e
d
.
/
/
/
 
N
e
t
w
o
r
k
 
m
o
d
e
s
 
a
l
s
o
 
p
u
m
p
 
i
n
 
t
h
e
 
t
h
r
o
t
t
l
e
 
s
p
i
n
,
 
a
n
d
 
t
h
e
 
i
n
-
g
a
m
e
 
m
e
n
u
'
s
/
/
/
 
m
o
d
a
l
 
p
u
m
p
 
(
`
0
x
0
0
6
2
3
1
2
0
`
)
 
a
n
d
 
t
h
e
 
e
x
i
t
 
a
n
d
 
o
u
t
c
o
m
e
 
w
a
i
t
s
 
p
u
m
p
 
f
r
o
m
 
t
h
e
i
r
/
/
/
 
o
w
n
 
l
o
o
p
s
,
 
s
o
 
t
h
o
s
e
 
p
a
s
s
e
s
 
k
e
e
p
 
t
h
e
 
p
e
r
-
p
a
s
s
 
p
u
m
p
.
 
S
o
 
d
o
e
s
 
a
 
p
u
b
l
i
s
h
e
d
/
/
/
 
r
e
s
u
l
t
 
t
h
e
 
e
x
i
t
 
r
o
u
t
e
r
 
l
e
a
v
e
s
 
w
a
i
t
i
n
g
 
f
o
r
 
a
 
c
o
m
m
a
n
d
e
r
 
c
l
i
p
:
 
n
o
 
M
a
i
n
_
T
i
c
k
/
/
/
 
r
u
n
s
 
w
h
i
l
e
 
i
t
 
w
a
i
t
s
 
(
`
A
p
p
:
:
s
e
r
v
i
c
e
_
m
a
t
c
h
_
r
u
n
t
i
m
e
_
o
n
c
e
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
 
f
n
 
m
a
i
n
_
t
i
c
k
_
o
w
n
s
_
a
u
d
i
o
_
p
u
m
p
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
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
_
a
l
l
o
w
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
 
b
o
o
l
 
{
 
 
 
 
l
e
t
 
m
a
t
c
h
_
s
t
a
t
e
 
=
 
&
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
;
 
 
 
 
a
u
d
i
o
_
p
u
m
p
_
f
o
l
l
o
w
s
_
m
a
i
n
_
t
i
c
k
(
 
 
 
 
 
 
 
 
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
_
m
o
d
e
(
)
,
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
r
e
e
n
 
=
=
 
G
a
m
e
S
c
r
e
e
n
:
:
I
n
G
a
m
e
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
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
_
a
l
l
o
w
e
d
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
m
a
t
c
h
_
s
t
a
t
e
.
s
t
a
r
t
u
p
.
a
d
m
i
t
s
_
o
r
d
i
n
a
r
y
_
t
i
c
k
(
)
,
 
 
 
 
 
 
 
 
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
i
n
_
g
a
m
e
_
m
e
n
u
.
i
s
_
o
p
e
n
(
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
m
a
t
c
h
_
s
t
a
t
e
.
d
e
b
u
g
_
p
a
u
s
e
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
m
a
t
c
h
_
s
t
a
t
e
.
s
c
e
n
a
r
i
o
_
e
x
i
t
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
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
m
a
t
c
h
_
s
t
a
t
e
.
s
c
e
n
a
r
i
o
_
o
u
t
c
o
m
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
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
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
A
p
p
:
:
l
o
c
a
l
_
o
u
t
c
o
m
e
_
e
x
i
t
_
r
e
a
d
y
(
s
t
a
t
e
)
,
 
 
 
 
)
}
/
/
/
 
[
`
m
a
i
n
_
t
i
c
k
_
o
w
n
s
_
a
u
d
i
o
_
p
u
m
p
`
]
'
s
 
d
e
c
i
s
i
o
n
:
 
a
n
 
a
d
m
i
t
t
e
d
 
m
a
t
c
h
 
i
n
/
/
/
 
`
g
_
G
a
m
e
M
o
d
e
`
 
0
 
o
r
 
5
,
 
o
n
 
a
 
p
a
s
s
 
n
o
 
l
o
o
p
 
o
f
 
i
t
s
 
o
w
n
 
p
u
m
p
s
.
f
n
 
a
u
d
i
o
_
p
u
m
p
_
f
o
l
l
o
w
s
_
m
a
i
n
_
t
i
c
k
(
m
o
d
e
:
 
S
e
s
s
i
o
n
M
o
d
e
,
 
m
a
t
c
h
_
a
d
m
i
t
t
e
d
:
 
b
o
o
l
,
 
o
w
n
_
l
o
o
p
:
 
b
o
o
l
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
m
o
d
e
.
i
s
_
s
i
n
g
l
e
_
p
l
a
y
e
r
(
)
 
&
&
 
m
a
t
c
h
_
a
d
m
i
t
t
e
d
 
&
&
 
!
o
w
n
_
l
o
o
p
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
s
t
r
u
c
t
 
W
a
l
l
C
l
o
c
k
S
e
r
v
i
c
e
A
d
m
i
s
s
i
o
n
 
{
 
 
 
 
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
:
 
b
o
o
l
,
 
 
 
 
t
a
c
t
i
c
a
l
_
m
u
t
a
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
}
/
/
/
 
M
a
p
 
t
h
e
 
a
p
p
'
s
 
t
w
o
 
p
a
u
s
e
 
s
o
u
r
c
e
s
 
o
n
t
o
 
t
h
e
i
r
 
d
i
s
t
i
n
c
t
 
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
 
e
f
f
e
c
t
s
.
/
/
/
 
A
 
r
e
a
l
 
i
n
-
s
c
e
n
a
r
i
o
 
m
o
d
a
l
 
f
o
l
l
o
w
s
 
t
h
e
 
n
a
t
i
v
e
 
s
e
r
v
i
c
e
 
p
u
m
p
 
f
o
r
 
b
o
t
h
 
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
/
/
/
 
a
n
d
 
t
a
c
t
i
c
a
l
-
v
i
e
w
 
m
u
t
a
t
i
o
n
.
 
V
E
R
A
'
s
 
d
e
v
e
l
o
p
e
r
 
p
a
u
s
e
 
h
a
s
 
n
o
 
n
a
t
i
v
e
 
m
o
d
a
l
,
 
s
o
/
/
/
 
i
t
 
s
t
o
p
s
 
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
 
o
n
l
y
 
a
n
d
 
l
e
a
v
e
s
 
o
r
d
i
n
a
r
y
 
p
e
r
-
r
e
n
d
e
r
 
c
a
m
e
r
a
/
p
l
a
c
e
m
e
n
t
/
/
/
 
u
p
d
a
t
e
s
 
a
d
m
i
t
t
e
d
.
/
/
/
/
/
/
 
`
P
r
o
c
e
s
s
M
o
d
a
l
S
e
r
v
i
c
e
P
u
m
p
 
@
 
0
x
0
0
6
2
3
1
2
0
`
 
r
u
n
s
 
M
a
i
n
_
T
i
c
k
 
b
e
h
i
n
d
 
a
 
m
o
d
a
l
 
o
n
l
y
/
/
/
 
o
u
t
s
i
d
e
 
`
g
_
G
a
m
e
M
o
d
e
`
 
0
 
a
n
d
 
5
;
 
o
f
f
l
i
n
e
,
 
i
t
 
s
e
r
v
i
c
e
s
 
m
e
s
s
a
g
e
s
 
a
n
d
 
r
e
p
a
i
n
t
s
/
/
/
 
w
i
t
h
 
t
h
e
 
w
o
r
l
d
 
f
r
o
z
e
n
.
 
I
t
s
 
o
t
h
e
r
 
b
l
o
c
k
e
r
s
,
 
t
h
e
 
l
o
b
b
y
 
b
y
t
e
 
`
0
x
0
0
A
8
D
6
0
E
`
,
/
/
/
 
t
h
e
 
c
o
u
n
t
e
r
 
`
0
x
0
0
A
8
D
A
B
4
`
 
a
n
d
 
M
a
i
n
_
T
i
c
k
'
s
 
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
 
b
y
t
e
 
`
0
x
0
0
A
B
C
D
5
8
`
/
/
/
 
(
r
e
a
d
 
b
y
 
`
0
x
0
0
5
5
C
B
F
0
`
)
,
 
s
t
a
y
 
c
l
e
a
r
 
h
e
r
e
:
 
V
E
R
A
'
s
 
i
n
-
g
a
m
e
 
m
o
d
a
l
 
p
a
s
s
 
n
e
v
e
r
/
/
/
 
r
u
n
s
 
i
n
s
i
d
e
 
M
a
i
n
_
T
i
c
k
,
 
e
v
e
n
t
 
e
x
e
c
u
t
i
o
n
 
o
r
 
t
h
e
 
l
o
b
b
y
.
f
n
 
w
a
l
l
_
c
l
o
c
k
_
s
e
r
v
i
c
e
_
a
d
m
i
s
s
i
o
n
(
 
 
 
 
p
a
u
s
e
d
:
 
b
o
o
l
,
 
 
 
 
m
o
d
a
l
_
o
p
e
n
:
 
b
o
o
l
,
 
 
 
 
m
o
d
e
:
 
S
e
s
s
i
o
n
M
o
d
e
,
)
 
-
>
 
W
a
l
l
C
l
o
c
k
S
e
r
v
i
c
e
A
d
m
i
s
s
i
o
n
 
{
 
 
 
 
l
e
t
 
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
 
=
 
!
m
o
d
a
l
_
o
p
e
n
 
|
|
 
m
o
d
e
.
i
s
_
n
e
t
w
o
r
k
(
)
;
 
 
 
 
W
a
l
l
C
l
o
c
k
S
e
r
v
i
c
e
A
d
m
i
s
s
i
o
n
 
{
 
 
 
 
 
 
 
 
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
:
 
i
f
 
m
o
d
a
l
_
o
p
e
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
!
p
a
u
s
e
d
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
,
 
 
 
 
}
}
/
/
/
 
R
a
w
 
p
e
r
-
p
a
s
s
 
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
 
f
o
r
 
o
n
e
 
i
n
-
g
a
m
e
 
r
u
n
t
i
m
e
 
a
d
v
a
n
c
e
.
 
T
h
e
 
w
a
l
l
-
c
l
o
c
k
 
a
n
d
/
/
/
 
e
x
a
c
t
-
s
t
e
p
 
e
n
t
r
i
e
s
 
f
i
l
l
 
e
v
e
r
y
 
f
i
e
l
d
 
f
r
o
m
 
l
i
v
e
 
s
t
a
t
e
,
 
s
o
 
t
h
e
 
f
r
e
e
z
e
 
m
a
t
r
i
x
/
/
/
 
c
a
n
 
b
e
 
e
x
e
r
c
i
s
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
a
m
e
 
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
o
n
s
u
l
t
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
u
n
t
i
m
e
P
a
s
s
I
n
p
u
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
 
e
x
a
c
t
_
s
t
e
p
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
 
w
i
n
d
o
w
 
o
w
n
s
 
t
h
e
 
f
o
r
e
g
r
o
u
n
d
;
 
g
a
t
e
s
 
i
n
p
u
t
 
p
o
l
l
i
n
g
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
 
w
i
n
d
o
w
_
a
c
t
i
v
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
h
e
 
d
e
a
c
t
i
v
a
t
e
d
 
w
i
n
d
o
w
 
f
r
e
e
z
e
s
 
t
h
e
 
w
o
r
l
d
 
 
 
 
/
/
/
 
(
`
A
p
p
S
t
a
t
e
:
:
f
o
c
u
s
_
f
r
e
e
z
e
_
a
c
t
i
v
e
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
 
f
o
c
u
s
_
f
r
o
z
e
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
(
c
r
a
t
e
)
 
s
t
a
r
t
u
p
_
a
d
m
i
t
t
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
(
c
r
a
t
e
)
 
f
r
a
m
e
_
s
t
e
p
p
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
(
c
r
a
t
e
)
 
p
a
u
s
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
(
c
r
a
t
e
)
 
s
c
e
n
a
r
i
o
_
p
a
u
s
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
(
c
r
a
t
e
)
 
m
e
n
u
_
o
p
e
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
(
c
r
a
t
e
)
 
s
e
s
s
i
o
n
_
m
o
d
e
:
 
S
e
s
s
i
o
n
M
o
d
e
,
 
 
 
 
/
/
/
 
T
h
e
 
f
r
a
m
e
 
p
a
c
e
r
'
s
 
p
u
r
e
 
t
i
m
i
n
g
 
a
n
s
w
e
r
 
(
`
s
h
o
u
l
d
_
a
d
m
i
t
`
 
w
i
t
h
 
n
o
 
p
a
u
s
e
 
 
 
 
/
/
/
 
b
l
o
c
k
)
.
 
P
a
u
s
e
/
m
e
n
u
 
s
e
r
v
i
c
e
 
b
l
o
c
k
i
n
g
 
i
s
 
a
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
 
d
e
c
i
s
i
o
n
,
 
n
o
t
 
b
y
 
 
 
 
/
/
/
 
t
h
e
 
p
a
c
e
r
 
c
o
n
s
u
l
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
 
p
a
c
e
r
_
t
i
m
i
n
g
_
a
d
m
i
t
s
:
 
b
o
o
l
,
 
 
 
 
/
/
/
 
`
W
a
i
t
_
F
o
r
_
P
l
a
y
e
r
s
`
 
i
s
 
w
a
i
t
i
n
g
 
f
o
r
 
a
 
p
e
e
r
'
s
 
f
r
a
m
e
s
:
 
n
o
 
f
r
a
m
e
 
c
o
m
m
i
t
s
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
 
n
e
t
w
o
r
k
_
w
a
i
t
:
 
b
o
o
l
,
 
 
 
 
/
/
/
 
I
t
s
 
d
i
a
l
o
g
 
0
x
E
A
 
i
s
 
o
p
e
n
:
 
t
h
e
 
w
a
i
t
 
l
o
o
p
 
s
t
o
p
s
 
s
e
r
v
i
c
i
n
g
 
t
a
c
t
i
c
a
l
 
i
n
p
u
t
 
 
 
 
/
/
/
 
a
n
d
 
d
r
a
w
i
n
g
 
(
`
0
x
0
0
6
4
9
7
E
C
`
 
n
e
e
d
s
 
`
!
b
V
a
r
2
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
 
n
e
t
w
o
r
k
_
d
i
a
l
o
g
_
o
p
e
n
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
 
a
d
m
i
s
s
i
o
n
 
o
u
t
c
o
m
e
 
o
f
 
o
n
e
 
r
u
n
t
i
m
e
 
p
a
s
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
u
n
t
i
m
e
P
a
s
s
D
e
c
i
s
i
o
n
 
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
 
r
u
n
_
s
i
m
:
 
b
o
o
l
,
 
 
 
 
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
 
t
i
c
k
_
l
a
n
e
:
 
T
i
c
k
L
a
n
e
,
 
 
 
 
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
 
a
d
m
i
t
t
e
d
_
b
y
_
p
a
c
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
(
c
r
a
t
e
)
 
t
a
c
t
i
c
a
l
_
m
u
t
a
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
 
 
 
 
/
/
/
 
M
a
i
n
_
T
i
c
k
'
s
 
i
n
p
u
t
 
p
o
l
l
,
 
w
h
i
c
h
 
w
r
i
t
e
s
 
t
h
e
 
r
i
g
h
t
-
d
r
a
g
 
l
a
t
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
 
s
c
r
o
l
l
_
i
n
p
u
t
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
a
m
e
r
a
 
m
a
y
 
t
a
k
e
 
t
h
e
 
s
c
r
o
l
l
 
s
t
e
p
s
 
i
t
s
 
o
w
n
 
c
l
o
c
k
 
o
w
e
s
 
t
h
i
s
 
p
a
s
s
 
 
 
 
/
/
/
 
(
`
i
n
p
u
t
:
:
c
a
m
e
r
a
`
)
:
 
`
s
c
r
o
l
l
_
i
n
p
u
t
`
'
s
 
l
i
f
e
c
y
c
l
e
 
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
 
p
a
c
e
r
'
s
 
t
i
m
i
n
g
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
a
m
e
r
a
_
s
c
r
o
l
l
:
 
b
o
o
l
,
 
 
 
 
/
/
/
 
G
a
m
e
 
f
r
a
m
e
s
 
a
r
e
 
r
u
n
n
i
n
g
,
 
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
i
s
 
p
a
s
s
'
s
 
t
i
m
i
n
g
.
 
O
n
l
y
 
t
h
e
n
 
d
o
 
 
 
 
/
/
/
 
F
o
l
l
o
w
 
a
n
d
 
a
 
c
i
n
e
m
a
t
i
c
 
p
a
n
 
r
e
w
r
i
t
e
 
t
h
e
 
v
i
e
w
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
r
a
m
e
s
_
r
u
n
n
i
n
g
:
 
b
o
o
l
,
 
 
 
 
/
/
/
 
G
S
c
r
e
e
n
 
I
n
p
u
t
 
4
F
4
3
2
0
 
r
e
a
c
h
e
s
 
S
i
d
e
b
a
r
 
A
c
t
i
o
n
 
6
A
7
7
8
0
 
t
h
i
s
 
p
a
s
s
.
 
 
 
 
/
/
/
 
M
a
i
n
_
T
i
c
k
 
p
o
l
l
s
 
i
t
 
(
5
5
D
8
A
B
)
 
o
n
l
y
 
w
i
t
h
 
t
h
e
 
w
i
n
d
o
w
 
a
c
t
i
v
e
 
(
A
8
E
D
8
0
)
 
a
n
d
 
n
o
 
 
 
 
/
/
/
 
i
n
-
g
a
m
e
 
m
e
n
u
 
(
A
8
E
D
A
0
)
,
 
o
n
l
i
n
e
 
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
u
r
n
s
 
b
e
f
o
r
e
 
i
t
 
w
h
i
l
e
 
t
h
e
 
 
 
 
/
/
/
 
s
c
e
n
a
r
i
o
 
p
a
u
s
e
s
 
(
5
5
D
8
2
E
.
.
5
5
D
8
7
7
)
;
 
W
a
i
t
_
F
o
r
_
P
l
a
y
e
r
s
 
p
o
l
l
s
 
i
t
 
u
n
t
i
l
 
 
 
 
/
/
/
 
d
i
a
l
o
g
 
0
x
E
A
 
o
p
e
n
s
 
(
6
4
9
7
E
C
)
.
 
U
n
l
i
k
e
 
`
s
c
r
o
l
l
_
i
n
p
u
t
`
,
 
n
o
 
V
E
R
A
 
p
o
l
i
c
y
 
 
 
 
/
/
/
 
w
i
d
e
n
s
 
i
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
 
s
i
d
e
b
a
r
_
a
c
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
}
/
/
/
 
D
e
c
i
d
e
 
o
n
e
 
i
n
-
g
a
m
e
 
r
u
n
t
i
m
e
 
p
a
s
s
 
f
r
o
m
 
r
a
w
 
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
.
 
T
h
i
s
 
i
s
 
t
h
e
 
s
i
n
g
l
e
/
/
/
 
f
r
e
e
z
e
 
c
o
n
t
r
a
c
t
 
f
o
r
 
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
 
a
d
m
i
s
s
i
o
n
 
a
n
d
 
S
i
d
e
b
a
r
 
A
c
t
i
o
n
'
s
 
v
i
s
i
t
s
:
/
/
/
 
p
a
u
s
e
d
/
m
e
n
u
 
r
e
d
r
a
w
s
,
 
f
o
c
u
s
-
f
r
o
z
e
n
 
w
i
n
d
o
w
s
,
 
m
i
s
s
i
n
g
 
s
t
a
r
t
u
p
 
r
e
c
e
i
p
t
s
,
 
a
n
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
 
p
a
c
e
r
 
w
i
n
d
o
w
s
 
a
l
l
 
r
e
s
o
l
v
e
 
t
o
 
`
r
u
n
_
s
i
m
:
 
f
a
l
s
e
`
,
 
a
n
d
 
a
 
c
o
m
m
i
t
t
e
d
/
/
/
 
n
e
t
w
o
r
k
-
m
o
d
a
l
 
f
r
a
m
e
 
k
e
e
p
s
 
i
t
s
 
n
o
n
-
`
O
r
d
i
n
a
r
y
`
 
l
a
n
e
.
 
`
s
i
d
e
b
a
r
_
a
c
t
i
o
n
_
g
a
t
e
_
m
a
t
r
i
x
`
/
/
/
 
p
i
n
s
 
t
h
e
 
m
a
t
r
i
x
 
t
h
r
o
u
g
h
 
t
h
i
s
 
f
u
n
c
t
i
o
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
 
d
e
c
i
d
e
_
r
u
n
t
i
m
e
_
p
a
s
s
(
i
n
p
u
t
s
:
 
R
u
n
t
i
m
e
P
a
s
s
I
n
p
u
t
s
)
 
-
>
 
R
u
n
t
i
m
e
P
a
s
s
D
e
c
i
s
i
o
n
 
{
 
 
 
 
i
f
 
i
n
p
u
t
s
.
e
x
a
c
t
_
s
t
e
p
 
&
&
 
!
i
n
p
u
t
s
.
n
e
t
w
o
r
k
_
w
a
i
t
 
{
 
 
 
 
 
 
 
 
/
/
 
E
x
a
c
t
 
d
i
a
g
n
o
s
t
i
c
 
s
t
e
p
p
i
n
g
 
i
s
 
a
n
 
e
x
p
l
i
c
i
t
 
r
e
q
u
e
s
t
,
 
n
o
t
 
a
 
w
a
l
l
-
c
l
o
c
k
 
 
 
 
 
 
 
 
/
/
 
m
o
d
a
l
 
p
u
m
p
:
 
i
t
 
a
d
v
a
n
c
e
s
 
e
x
a
c
t
l
y
 
o
n
e
 
O
r
d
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
 
e
v
e
n
 
w
h
i
l
e
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
a
p
p
 
i
s
 
p
a
u
s
e
d
,
 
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
c
o
r
d
s
 
p
a
c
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
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
R
u
n
t
i
m
e
P
a
s
s
D
e
c
i
s
i
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
_
s
i
m
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
l
a
n
e
:
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
a
d
m
i
t
t
e
d
_
b
y
_
p
a
c
e
r
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
c
r
o
l
l
_
i
n
p
u
t
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
c
a
m
e
r
a
_
s
c
r
o
l
l
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
s
_
r
u
n
n
i
n
g
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
b
a
r
_
a
c
t
i
o
n
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
}
 
 
 
 
l
e
t
 
s
e
r
v
i
c
e
 
=
 
 
 
 
 
 
 
 
w
a
l
l
_
c
l
o
c
k
_
s
e
r
v
i
c
e
_
a
d
m
i
s
s
i
o
n
(
i
n
p
u
t
s
.
p
a
u
s
e
d
,
 
i
n
p
u
t
s
.
m
e
n
u
_
o
p
e
n
,
 
i
n
p
u
t
s
.
s
e
s
s
i
o
n
_
m
o
d
e
)
;
 
 
 
 
l
e
t
 
p
a
c
e
r
_
a
d
m
i
t
t
e
d
 
=
 
s
e
r
v
i
c
e
.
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
 
&
&
 
i
n
p
u
t
s
.
p
a
c
e
r
_
t
i
m
i
n
g
_
a
d
m
i
t
s
;
 
 
 
 
l
e
t
 
s
c
e
n
a
r
i
o
_
b
l
o
c
k
s
 
=
 
 
 
 
 
 
 
 
s
u
p
e
r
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
p
a
u
s
e
:
:
b
l
o
c
k
s
_
m
a
i
n
_
t
i
c
k
(
i
n
p
u
t
s
.
s
e
s
s
i
o
n
_
m
o
d
e
,
 
i
n
p
u
t
s
.
s
c
e
n
a
r
i
o
_
p
a
u
s
e
d
)
;
 
 
 
 
l
e
t
 
f
r
a
m
e
_
g
a
t
e
 
=
 
 
 
 
 
 
 
 
!
i
n
p
u
t
s
.
f
o
c
u
s
_
f
r
o
z
e
n
 
&
&
 
!
s
c
e
n
a
r
i
o
_
b
l
o
c
k
s
 
&
&
 
i
n
p
u
t
s
.
s
t
a
r
t
u
p
_
a
d
m
i
t
t
e
d
 
&
&
 
!
i
n
p
u
t
s
.
n
e
t
w
o
r
k
_
w
a
i
t
;
 
 
 
 
l
e
t
 
r
u
n
_
s
i
m
 
=
 
f
r
a
m
e
_
g
a
t
e
 
&
&
 
(
i
n
p
u
t
s
.
f
r
a
m
e
_
s
t
e
p
p
i
n
g
 
|
|
 
p
a
c
e
r
_
a
d
m
i
t
t
e
d
)
;
 
 
 
 
l
e
t
 
t
i
c
k
_
l
a
n
e
 
=
 
i
f
 
i
n
p
u
t
s
.
p
a
u
s
e
d
 
&
&
 
i
n
p
u
t
s
.
s
e
s
s
i
o
n
_
m
o
d
e
.
i
s
_
n
e
t
w
o
r
k
(
)
 
{
 
 
 
 
 
 
 
 
T
i
c
k
L
a
n
e
:
:
N
e
t
w
o
r
k
M
o
d
a
l
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
 
 
 
 
}
;
 
 
 
 
l
e
t
 
i
n
p
u
t
_
g
a
t
e
 
=
 
i
n
p
u
t
s
.
w
i
n
d
o
w
_
a
c
t
i
v
e
 
 
 
 
 
 
 
 
&
&
 
i
n
p
u
t
s
.
s
t
a
r
t
u
p
_
a
d
m
i
t
t
e
d
 
 
 
 
 
 
 
 
&
&
 
s
e
r
v
i
c
e
.
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
 
 
 
 
 
 
 
 
&
&
 
!
i
n
p
u
t
s
.
n
e
t
w
o
r
k
_
d
i
a
l
o
g
_
o
p
e
n
;
 
 
 
 
/
/
 
V
E
R
A
'
s
 
d
e
v
e
l
o
p
e
r
-
p
a
u
s
e
 
c
a
m
e
r
a
 
a
n
d
 
t
h
e
 
e
x
i
s
t
i
n
g
 
n
e
t
w
o
r
k
 
p
o
l
i
c
y
.
 
 
 
 
l
e
t
 
i
n
p
u
t
_
b
e
t
w
e
e
n
_
f
r
a
m
e
s
 
=
 
 
 
 
 
 
 
 
(
i
n
p
u
t
s
.
p
a
u
s
e
d
 
&
&
 
!
i
n
p
u
t
s
.
m
e
n
u
_
o
p
e
n
)
 
|
|
 
i
n
p
u
t
s
.
s
e
s
s
i
o
n
_
m
o
d
e
.
i
s
_
n
e
t
w
o
r
k
(
)
;
 
 
 
 
l
e
t
 
s
c
r
o
l
l
_
i
n
p
u
t
 
=
 
i
n
p
u
t
_
g
a
t
e
 
&
&
 
(
r
u
n
_
s
i
m
 
|
|
 
i
n
p
u
t
_
b
e
t
w
e
e
n
_
f
r
a
m
e
s
)
;
 
 
 
 
R
u
n
t
i
m
e
P
a
s
s
D
e
c
i
s
i
o
n
 
{
 
 
 
 
 
 
 
 
r
u
n
_
s
i
m
,
 
 
 
 
 
 
 
 
t
i
c
k
_
l
a
n
e
,
 
 
 
 
 
 
 
 
a
d
m
i
t
t
e
d
_
b
y
_
p
a
c
e
r
:
 
r
u
n
_
s
i
m
 
&
&
 
!
i
n
p
u
t
s
.
f
r
a
m
e
_
s
t
e
p
p
i
n
g
 
&
&
 
p
a
c
e
r
_
a
d
m
i
t
t
e
d
,
 
 
 
 
 
 
 
 
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
:
 
s
e
r
v
i
c
e
.
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
 
&
&
 
!
i
n
p
u
t
s
.
n
e
t
w
o
r
k
_
d
i
a
l
o
g
_
o
p
e
n
,
 
 
 
 
 
 
 
 
/
/
 
M
a
i
n
_
T
i
c
k
 
p
o
l
l
s
 
G
S
c
r
e
e
n
 
i
n
p
u
t
 
a
t
 
0
x
5
5
D
8
A
B
.
 
T
h
r
o
t
t
l
e
F
r
a
m
e
'
s
 
o
f
f
l
i
n
e
 
 
 
 
 
 
 
 
/
/
 
m
o
d
e
s
 
0
/
5
 
s
k
i
p
 
i
t
s
 
e
x
t
r
a
 
p
o
l
l
 
a
t
 
0
x
5
5
E
2
5
3
,
 
s
o
 
a
 
r
e
d
r
a
w
 
d
u
r
i
n
g
 
t
h
a
t
 
 
 
 
 
 
 
 
/
/
 
w
a
i
t
 
m
u
s
t
 
n
o
t
 
l
a
t
c
h
 
a
 
r
i
g
h
t
 
d
r
a
g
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
s
:
 
 
 
 
 
 
 
 
/
/
 
t
o
o
l
s
/
i
n
p
u
t
_
o
r
a
c
l
e
/
f
a
s
t
_
s
c
r
o
l
l
.
j
s
o
n
 
(
t
h
r
o
t
t
l
e
_
c
a
s
e
s
)
.
 
 
 
 
 
 
 
 
s
c
r
o
l
l
_
i
n
p
u
t
,
 
 
 
 
 
 
 
 
/
/
 
S
c
r
o
l
l
 
s
t
e
p
s
 
r
u
n
 
b
e
t
w
e
e
n
 
g
a
m
e
 
f
r
a
m
e
s
 
t
o
o
.
 
A
 
s
c
e
n
a
r
i
o
 
p
a
u
s
e
 
i
s
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
s
t
o
p
 
t
h
a
t
 
r
e
m
a
i
n
s
:
 
M
a
i
n
_
T
i
c
k
 
r
e
t
u
r
n
s
 
b
e
f
o
r
e
 
i
n
p
u
t
 
(
0
x
5
5
D
8
3
0
.
.
0
x
5
5
D
8
5
9
)
.
 
 
 
 
 
 
 
 
c
a
m
e
r
a
_
s
c
r
o
l
l
:
 
i
n
p
u
t
_
g
a
t
e
 
&
&
 
(
!
s
c
e
n
a
r
i
o
_
b
l
o
c
k
s
 
|
|
 
i
n
p
u
t
_
b
e
t
w
e
e
n
_
f
r
a
m
e
s
)
,
 
 
 
 
 
 
 
 
f
r
a
m
e
s
_
r
u
n
n
i
n
g
:
 
f
r
a
m
e
_
g
a
t
e
 
&
&
 
!
i
n
p
u
t
s
.
p
a
u
s
e
d
,
 
 
 
 
 
 
 
 
s
i
d
e
b
a
r
_
a
c
t
i
o
n
:
 
i
n
p
u
t
s
.
w
i
n
d
o
w
_
a
c
t
i
v
e
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
i
n
p
u
t
s
.
s
t
a
r
t
u
p
_
a
d
m
i
t
t
e
d
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
i
n
p
u
t
s
.
m
e
n
u
_
o
p
e
n
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
i
n
p
u
t
s
.
n
e
t
w
o
r
k
_
d
i
a
l
o
g
_
o
p
e
n
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
s
c
e
n
a
r
i
o
_
b
l
o
c
k
s
,
 
 
 
 
}
}
/
/
/
 
`
m
a
i
n
_
t
i
c
k
_
p
u
m
p
s
_
a
u
d
i
o
`
 
(
[
`
m
a
i
n
_
t
i
c
k
_
o
w
n
s
_
a
u
d
i
o
_
p
u
m
p
`
]
)
 
r
u
n
s
 
t
h
e
 
a
u
d
i
o
/
/
/
 
s
e
r
v
i
c
e
 
a
t
 
M
a
i
n
_
T
i
c
k
'
s
 
o
w
n
 
p
o
i
n
t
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
 
o
n
c
e
 
p
e
r
 
p
a
s
s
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
d
v
a
n
c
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
r
u
n
t
i
m
e
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
n
o
w
_
m
s
:
 
u
6
4
,
 
 
 
 
m
a
i
n
_
t
i
c
k
_
p
u
m
p
s
_
a
u
d
i
o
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
 
 
 
 
l
e
t
 
s
t
a
r
t
u
p
_
a
d
m
i
t
t
e
d
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
t
a
r
t
u
p
.
a
d
m
i
t
s
_
o
r
d
i
n
a
r
y
_
t
i
c
k
(
)
;
 
 
 
 
i
f
 
!
s
t
a
r
t
u
p
_
a
d
m
i
t
t
e
d
 
{
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
A
c
c
e
p
t
e
d
 
m
a
t
c
h
 
t
i
c
k
 
b
l
o
c
k
e
d
:
 
m
a
t
c
h
i
n
g
 
R
u
s
t
 
L
0
 
r
e
c
e
i
p
t
 
i
s
 
a
b
s
e
n
t
"
)
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
w
h
o
l
e
 
p
a
s
s
 
i
s
 
s
k
i
p
p
e
d
:
 
n
o
t
h
i
n
g
 
b
e
l
o
w
 
m
a
y
 
r
u
n
 
u
n
-
r
e
c
e
i
p
t
e
d
.
 
T
h
e
 
 
 
 
 
 
 
 
/
/
 
r
u
n
t
i
m
e
 
d
e
c
i
s
i
o
n
 
r
e
-
c
h
e
c
k
s
 
t
h
e
 
s
a
m
e
 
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
o
 
t
h
e
 
f
r
e
e
z
e
 
c
o
n
t
r
a
c
t
 
 
 
 
 
 
 
 
/
/
 
s
t
a
y
s
 
c
o
m
p
l
e
t
e
 
e
v
e
n
 
w
i
t
h
o
u
t
 
t
h
i
s
 
c
a
l
l
-
s
i
t
e
 
r
e
t
u
r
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
 
 
 
 
a
d
v
a
n
c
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
r
u
n
t
i
m
e
_
m
o
d
e
(
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
W
a
l
l
C
l
o
c
k
 
{
 
n
o
w
_
m
s
 
}
,
 
 
 
 
 
 
 
 
s
t
a
r
t
u
p
_
a
d
m
i
t
t
e
d
,
 
 
 
 
 
 
 
 
m
a
i
n
_
t
i
c
k
_
p
u
m
p
s
_
a
u
d
i
o
,
 
 
 
 
)
}
/
/
/
 
A
d
v
a
n
c
e
 
e
x
a
c
t
l
y
 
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
e
p
 
f
o
r
 
t
h
e
 
h
i
d
d
e
n
 
t
a
c
t
i
c
a
l
/
/
/
 
c
h
e
c
k
p
o
i
n
t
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
 
s
t
r
i
c
t
e
r
 
t
h
a
n
 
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
 
a
p
p
 
p
u
m
p
:
 
s
a
n
d
b
o
x
 
a
d
m
i
s
s
i
o
n
 
i
s
 
n
o
t
/
/
/
 
s
u
f
f
i
c
i
e
n
t
,
 
t
h
e
 
s
c
r
e
e
n
 
m
u
s
t
 
b
e
 
`
I
n
G
a
m
e
`
,
 
a
n
d
 
t
h
e
 
l
i
v
e
 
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
 
c
l
o
c
k
 
m
u
s
t
/
/
/
 
m
o
v
e
 
b
y
 
e
x
a
c
t
l
y
 
o
n
e
 
g
a
m
e
p
l
a
y
 
f
r
a
m
e
.
 
T
h
e
 
l
o
c
a
l
 
p
a
c
e
r
 
i
s
 
r
e
-
a
n
c
h
o
r
e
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
e
 
s
t
e
p
 
s
o
 
a
 
p
r
i
o
r
 
w
a
l
l
-
c
l
o
c
k
 
i
n
t
e
r
v
a
l
 
c
a
n
n
o
t
 
l
e
a
k
 
i
n
t
o
 
n
o
r
m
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
d
v
a
n
c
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
r
u
n
t
i
m
e
_
e
x
a
c
t
_
s
t
e
p
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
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
E
x
a
c
t
S
t
e
p
R
e
c
e
i
p
t
,
 
E
x
a
c
t
S
t
e
p
E
r
r
o
r
>
 
{
 
 
 
 
l
e
t
 
a
d
m
i
t
t
e
d
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
t
a
r
t
u
p
.
a
d
m
i
t
s
_
e
x
a
c
t
_
s
t
e
p
(
)
;
 
 
 
 
i
f
 
!
a
d
m
i
t
t
e
d
 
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
E
x
a
c
t
S
t
e
p
E
r
r
o
r
:
:
M
i
s
s
i
n
g
A
d
m
i
t
t
e
d
W
o
r
l
d
)
;
 
 
 
 
}
 
 
 
 
i
f
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
r
e
e
n
 
!
=
 
G
a
m
e
S
c
r
e
e
n
:
:
I
n
G
a
m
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
E
x
a
c
t
S
t
e
p
E
r
r
o
r
:
:
S
c
r
e
e
n
N
o
t
I
n
G
a
m
e
)
;
 
 
 
 
}
 
 
 
 
/
/
 
A
 
t
i
c
k
 
a
n
 
e
a
r
l
i
e
r
 
p
a
s
s
 
s
e
n
t
 
t
o
 
t
h
e
 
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
 
t
h
r
e
a
d
 
f
i
n
i
s
h
e
s
 
f
i
r
s
t
,
 
 
 
 
/
/
 
s
o
 
t
h
e
 
s
t
e
p
 
i
s
 
c
o
u
n
t
e
d
 
o
n
 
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
,
 
n
o
t
 
t
h
e
 
p
u
b
l
i
s
h
e
d
 
f
r
a
m
e
.
 
 
 
 
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
f
r
a
m
e
(
s
t
a
t
e
)
;
 
 
 
 
l
e
t
 
(
t
i
c
k
_
b
e
f
o
r
e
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
_
b
e
f
o
r
e
)
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
r
t
|
 
&
r
t
.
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
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
s
i
m
|
 
(
s
i
m
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
,
 
s
i
m
.
s
e
s
s
i
o
n
(
)
.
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
(
)
)
)
 
 
 
 
 
 
 
 
.
o
k
_
o
r
(
E
x
a
c
t
S
t
e
p
E
r
r
o
r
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
M
i
s
s
i
n
g
)
?
;
 
 
 
 
a
d
v
a
n
c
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
r
u
n
t
i
m
e
_
m
o
d
e
(
s
t
a
t
e
,
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
E
x
a
c
t
O
n
e
S
t
e
p
,
 
a
d
m
i
t
t
e
d
,
 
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
 
n
o
w
_
m
s
 
=
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
;
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
f
r
a
m
e
_
p
a
c
e
r
.
r
e
a
n
c
h
o
r
(
n
o
w
_
m
s
)
;
 
 
 
 
l
e
t
 
(
t
i
c
k
_
a
f
t
e
r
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
_
a
f
t
e
r
)
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
r
t
|
 
&
r
t
.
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
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
s
i
m
|
 
(
s
i
m
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
,
 
s
i
m
.
s
e
s
s
i
o
n
(
)
.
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
(
)
)
)
 
 
 
 
 
 
 
 
.
o
k
_
o
r
(
E
x
a
c
t
S
t
e
p
E
r
r
o
r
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
M
i
s
s
i
n
g
)
?
;
 
 
 
 
l
e
t
 
r
e
c
e
i
p
t
 
=
 
E
x
a
c
t
S
t
e
p
R
e
c
e
i
p
t
 
{
 
 
 
 
 
 
 
 
t
i
c
k
_
b
e
f
o
r
e
,
 
 
 
 
 
 
 
 
t
i
c
k
_
a
f
t
e
r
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
_
b
e
f
o
r
e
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
_
a
f
t
e
r
,
 
 
 
 
}
;
 
 
 
 
v
a
l
i
d
a
t
e
_
e
x
a
c
t
_
s
t
e
p
_
r
e
c
e
i
p
t
(
r
e
c
e
i
p
t
)
?
;
 
 
 
 
O
k
(
r
e
c
e
i
p
t
)
}
f
n
 
v
a
l
i
d
a
t
e
_
e
x
a
c
t
_
s
t
e
p
_
r
e
c
e
i
p
t
(
r
e
c
e
i
p
t
:
 
E
x
a
c
t
S
t
e
p
R
e
c
e
i
p
t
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
(
)
,
 
E
x
a
c
t
S
t
e
p
E
r
r
o
r
>
 
{
 
 
 
 
l
e
t
 
t
i
c
k
_
d
e
l
t
a
 
=
 
r
e
c
e
i
p
t
.
t
i
c
k
_
a
f
t
e
r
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
s
u
b
(
r
e
c
e
i
p
t
.
t
i
c
k
_
b
e
f
o
r
e
)
;
 
 
 
 
i
f
 
t
i
c
k
_
d
e
l
t
a
 
!
=
 
1
 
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
E
x
a
c
t
S
t
e
p
E
r
r
o
r
:
:
T
i
c
k
D
e
l
t
a
 
{
 
a
c
t
u
a
l
:
 
t
i
c
k
_
d
e
l
t
a
 
}
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
f
r
a
m
e
_
d
e
l
t
a
 
=
 
r
e
c
e
i
p
t
 
 
 
 
 
 
 
 
.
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
_
a
f
t
e
r
 
 
 
 
 
 
 
 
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
r
e
c
e
i
p
t
.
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
_
b
e
f
o
r
e
)
;
 
 
 
 
i
f
 
f
r
a
m
e
_
d
e
l
t
a
 
!
=
 
1
 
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
E
x
a
c
t
S
t
e
p
E
r
r
o
r
:
:
F
r
a
m
e
D
e
l
t
a
 
{
 
 
 
 
 
 
 
 
 
 
 
 
a
c
t
u
a
l
:
 
f
r
a
m
e
_
d
e
l
t
a
,
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
}
 
 
 
 
O
k
(
(
)
)
}
f
n
 
a
d
v
a
n
c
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
r
u
n
t
i
m
e
_
m
o
d
e
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
m
o
d
e
:
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
,
 
 
 
 
s
t
a
r
t
u
p
_
a
d
m
i
t
t
e
d
:
 
b
o
o
l
,
 
 
 
 
m
a
i
n
_
t
i
c
k
_
p
u
m
p
s
_
a
u
d
i
o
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
 
 
 
 
l
e
t
 
r
e
p
l
a
y
i
n
g
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
i
s
_
r
e
p
l
a
y
_
p
l
a
y
b
a
c
k
(
)
;
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
y
n
c
_
m
u
l
t
i
p
l
a
y
e
r
_
p
a
u
s
e
_
c
l
o
c
k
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
)
;
 
 
 
 
/
/
 
E
x
e
c
u
t
e
D
o
L
i
s
t
6
4
C
D
0
C
 
i
s
 
a
 
b
l
o
c
k
i
n
g
 
m
e
s
s
a
g
e
 
b
o
x
 
i
n
s
i
d
e
 
t
h
i
s
 
f
r
a
m
e
.
 
E
v
e
n
 
 
 
 
/
/
 
e
x
a
c
t
-
s
t
e
p
 
d
i
a
g
n
o
s
t
i
c
s
 
m
u
s
t
 
n
o
t
 
a
d
m
i
t
 
a
n
o
t
h
e
r
 
L
o
g
i
c
 
p
a
s
s
 
w
h
i
l
e
 
i
t
 
w
a
i
t
s
.
 
 
 
 
i
f
 
s
u
p
e
r
:
:
n
e
t
w
o
r
k
_
f
a
i
l
u
r
e
:
:
p
e
n
d
i
n
g
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
n
e
t
w
o
r
k
_
f
a
i
l
u
r
e
:
:
s
h
o
w
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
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
 
 
 
 
i
f
 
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
A
p
p
:
:
h
o
u
s
e
_
o
u
t
c
o
m
e
_
w
a
i
t
_
p
e
n
d
i
n
g
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
/
/
 
H
o
u
s
e
4
F
8
6
4
9
/
4
F
8
7
7
2
 
s
e
r
v
i
c
e
s
4
8
D
0
8
0
 
i
n
s
i
d
e
 
t
h
i
s
 
M
a
i
n
_
T
i
c
k
;
 
 
 
 
 
 
 
 
/
/
 
i
t
 
n
e
v
e
r
 
r
e
-
e
n
t
e
r
s
5
5
D
7
C
2
'
s
 
t
i
m
e
d
-
p
a
u
s
e
/
C
h
r
o
n
o
/
i
n
p
u
t
 
p
r
e
l
u
d
e
.
 
 
 
 
 
 
 
 
l
e
t
 
c
o
m
p
l
e
t
e
d
 
=
 
a
d
v
a
n
c
e
_
o
n
e
_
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
_
f
r
a
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
F
r
a
m
e
R
e
s
u
m
e
:
:
O
u
t
c
o
m
e
W
a
i
t
,
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
s
y
n
c
_
m
u
l
t
i
p
l
a
y
e
r
_
p
a
u
s
e
_
c
l
o
c
k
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
)
;
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
c
o
m
p
l
e
t
e
d
;
 
 
 
 
}
 
 
 
 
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
i
n
p
u
t
:
:
c
o
m
m
a
n
d
s
:
:
r
e
c
o
n
c
i
l
e
_
p
a
i
d
_
s
u
p
e
r
_
w
e
a
p
o
n
_
c
u
r
s
o
r
(
s
t
a
t
e
)
;
 
 
 
 
/
/
 
V
E
R
A
'
s
 
c
a
n
o
n
i
c
a
l
 
p
a
u
s
e
 
b
a
r
r
i
e
r
 
i
s
 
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
 
e
v
e
n
 
f
o
r
 
d
i
a
g
n
o
s
t
i
c
 
 
 
 
/
/
 
e
x
a
c
t
 
s
t
e
p
p
i
n
g
.
 
T
h
e
 
d
e
r
i
v
e
d
 
p
r
e
d
i
c
a
t
e
 
b
e
c
o
m
e
s
 
t
r
u
e
 
o
n
l
y
 
a
f
t
e
r
 
t
h
e
 
 
 
 
/
/
 
e
n
t
i
r
e
 
b
a
r
r
i
e
r
 
f
r
a
m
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
 
a
 
r
e
t
a
i
n
e
d
 
n
e
t
w
o
r
k
 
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
,
 
f
i
n
i
s
h
e
s
.
 
 
 
 
/
/
 
T
r
a
n
s
p
o
r
t
 
a
n
d
 
U
I
 
c
o
n
t
i
n
u
e
 
i
n
 
t
h
e
 
o
u
t
e
r
 
s
e
r
v
i
c
e
 
l
o
o
p
.
 
 
 
 
i
f
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
u
l
t
i
p
l
a
y
e
r
_
p
a
u
s
e
d
(
)
 
 
 
 
 
 
 
 
|
|
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
n
a
r
r
a
t
i
v
e
_
s
y
n
c
.
p
e
n
d
i
n
g
(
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
 
 
 
 
i
f
 
!
r
e
p
l
a
y
i
n
g
 
{
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
b
u
i
l
d
_
r
e
p
e
a
t
:
:
t
o
p
_
u
p
(
s
t
a
t
e
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
f
r
a
m
e
_
s
t
e
p
p
i
n
g
 
=
 
m
a
t
c
h
e
s
!
(
m
o
d
e
,
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
W
a
l
l
C
l
o
c
k
 
{
 
.
.
 
}
)
 
 
 
 
 
 
 
 
&
&
 
s
t
a
t
e
.
d
i
a
g
.
d
e
b
u
g
_
f
r
a
m
e
_
s
t
e
p
_
r
e
q
u
e
s
t
e
d
;
 
 
 
 
l
e
t
 
r
e
s
u
m
e
_
w
a
i
t
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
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
r
t
|
 
r
t
.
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
.
p
e
n
d
i
n
g
_
n
e
t
w
o
r
k
_
w
a
i
t
(
)
)
;
 
 
 
 
/
/
 
L
o
c
a
l
l
y
 
p
a
c
e
d
 
f
r
a
m
e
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
 
d
u
e
 
t
i
m
e
;
 
s
e
e
 
`
a
d
m
i
t
t
e
d
_
f
r
a
m
e
_
s
t
a
r
t
_
m
s
`
.
 
 
 
 
l
e
t
 
m
u
t
 
p
a
c
e
d
_
f
r
a
m
e
_
s
t
a
r
t
_
m
s
 
=
 
N
o
n
e
;
 
 
 
 
l
e
t
 
p
a
c
e
r
_
t
i
m
i
n
g
_
a
d
m
i
t
s
 
=
 
m
a
t
c
h
 
m
o
d
e
 
{
 
 
 
 
 
 
 
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
W
a
l
l
C
l
o
c
k
 
{
 
n
o
w
_
m
s
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
P
u
r
e
 
t
i
m
i
n
g
 
c
o
n
s
u
l
t
;
 
p
a
u
s
e
/
m
e
n
u
 
b
l
o
c
k
i
n
g
 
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
 
d
e
c
i
s
i
o
n
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
g
a
m
e
_
s
p
e
e
d
,
 
n
e
t
w
o
r
k
_
f
p
s
)
 
=
 
l
o
c
a
l
_
p
a
c
i
n
g
_
i
n
p
u
t
s
(
s
t
a
t
e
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
l
i
v
e
)
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
l
i
v
e
_
n
e
t
w
o
r
k
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
f
i
l
t
e
r
(
|
l
i
v
e
|
 
l
i
v
e
.
u
s
e
s
_
s
e
q
u
e
n
c
e
d
_
l
o
c
k
s
t
e
p
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
i
v
e
.
h
a
s
_
t
e
r
m
i
n
a
l
_
n
e
t
w
o
r
k
_
e
r
r
o
r
(
)
 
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
 
l
e
t
 
S
o
m
e
(
r
u
n
t
i
m
e
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
m
e
 
=
 
r
u
n
t
i
m
e
.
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
.
s
e
s
s
i
o
n
(
)
.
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
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
n
p
u
t
s
 
=
 
o
n
l
i
n
e
_
p
a
c
i
n
g
_
i
n
p
u
t
s
(
s
t
a
t
e
,
 
f
r
a
m
e
,
 
n
o
w
_
m
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
f
r
a
m
e
_
p
a
c
e
r
.
a
d
m
i
t
s
_
o
n
l
i
n
e
_
f
r
a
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
u
t
i
l
:
:
t
i
m
e
:
:
I
n
s
t
a
n
t
:
:
n
o
w
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
i
v
e
.
c
o
m
m
i
t
t
e
d
_
f
r
o
n
t
i
e
r
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
p
u
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
u
m
e
_
w
a
i
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
p
a
c
e
r
 
=
 
&
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
f
r
a
m
e
_
p
a
c
e
r
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
c
e
d
_
f
r
a
m
e
_
s
t
a
r
t
_
m
s
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
p
a
c
e
r
.
a
d
m
i
t
t
e
d
_
f
r
a
m
e
_
s
t
a
r
t
_
m
s
(
n
o
w
_
m
s
,
 
g
a
m
e
_
s
p
e
e
d
,
 
n
e
t
w
o
r
k
_
f
p
s
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
c
e
r
.
s
h
o
u
l
d
_
a
d
m
i
t
(
n
o
w
_
m
s
,
 
g
a
m
e
_
s
p
e
e
d
,
 
n
e
t
w
o
r
k
_
f
p
s
,
 
f
a
l
s
e
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
E
x
a
c
t
O
n
e
S
t
e
p
 
=
>
 
f
a
l
s
e
,
 
 
 
 
}
;
 
 
 
 
l
e
t
 
w
a
l
l
_
m
s
 
=
 
m
a
t
c
h
 
m
o
d
e
 
{
 
 
 
 
 
 
 
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
W
a
l
l
C
l
o
c
k
 
{
 
n
o
w
_
m
s
 
}
 
=
>
 
n
o
w
_
m
s
,
 
 
 
 
 
 
 
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
E
x
a
c
t
O
n
e
S
t
e
p
 
=
>
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
,
 
 
 
 
}
;
 
 
 
 
l
e
t
 
f
r
a
m
e
_
s
t
a
r
t
_
m
s
 
=
 
p
a
c
e
d
_
f
r
a
m
e
_
s
t
a
r
t
_
m
s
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
w
a
l
l
_
m
s
)
;
 
 
 
 
l
e
t
 
s
e
r
v
i
c
e
_
l
i
v
e
 
=
 
m
a
t
c
h
e
s
!
(
m
o
d
e
,
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
W
a
l
l
C
l
o
c
k
 
{
 
.
.
 
}
)
 
 
 
 
 
 
 
 
&
&
 
!
r
e
p
l
a
y
i
n
g
 
 
 
 
 
 
 
 
&
&
 
!
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
i
n
_
g
a
m
e
_
m
e
n
u
.
i
s
_
o
p
e
n
(
)
 
 
 
 
 
 
 
 
&
&
 
!
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
d
e
b
u
g
_
p
a
u
s
e
 
 
 
 
 
 
 
 
&
&
 
!
s
t
a
t
e
.
f
o
c
u
s
_
f
r
e
e
z
e
_
a
c
t
i
v
e
(
)
;
 
 
 
 
i
f
 
s
e
r
v
i
c
e
_
l
i
v
e
 
{
 
 
 
 
 
 
 
 
s
u
p
e
r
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
p
a
u
s
e
:
:
p
o
l
l
(
s
t
a
t
e
,
 
w
a
l
l
_
m
s
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
s
c
e
n
a
r
i
o
_
p
a
u
s
e
d
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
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
r
t
|
 
r
t
.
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
.
s
e
s
s
i
o
n
(
)
.
s
c
e
n
a
r
i
o
_
p
a
u
s
e
d
(
)
)
;
 
 
 
 
i
f
 
s
e
r
v
i
c
e
_
l
i
v
e
 
 
 
 
 
 
 
 
&
&
 
s
u
p
e
r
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
p
a
u
s
e
:
:
b
l
o
c
k
s
_
m
a
i
n
_
t
i
c
k
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
_
m
o
d
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
c
e
n
a
r
i
o
_
p
a
u
s
e
d
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
&
&
 
p
a
c
e
r
_
t
i
m
i
n
g
_
a
d
m
i
t
s
 
 
 
 
{
 
 
 
 
 
 
 
 
/
/
 
M
a
i
n
_
T
i
c
k
5
5
D
8
3
0
.
.
5
5
D
8
5
9
 
s
e
r
v
i
c
e
s
5
3
B
5
6
0
 
a
n
d
 
r
e
t
u
r
n
s
 
w
i
t
h
o
u
t
 
L
o
g
i
c
.
 
 
 
 
 
 
 
 
/
/
 
A
 
F
i
n
i
s
h
 
h
e
r
e
 
a
d
m
i
t
s
 
t
h
e
 
w
o
r
l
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
 
f
o
l
l
o
w
i
n
g
 
p
a
s
s
.
 
I
t
s
 
 
 
 
 
 
 
 
/
/
 
N
e
t
w
o
r
k
_
S
e
r
v
i
c
e
L
o
o
p
 
(
`
0
x
0
0
5
5
D
8
3
5
`
)
 
c
o
m
e
s
 
f
i
r
s
t
.
 
 
 
 
 
 
 
 
i
f
 
m
a
i
n
_
t
i
c
k
_
p
u
m
p
s
_
a
u
d
i
o
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
u
m
p
_
a
u
d
i
o
_
s
e
r
v
i
c
e
(
s
t
a
t
e
,
 
w
a
l
l
_
m
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
u
p
e
r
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
p
a
u
s
e
:
:
a
p
p
l
y
_
s
e
r
v
i
c
e
(
s
t
a
t
e
,
 
S
c
e
n
a
r
i
o
S
e
r
v
i
c
e
I
n
p
u
t
:
:
S
t
e
p
C
h
r
o
n
o
S
c
r
e
e
n
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
p
l
a
t
f
o
r
m
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
a
m
e
_
p
a
c
e
r
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
c
o
r
d
_
a
d
m
i
t
t
e
d
_
f
r
a
m
e
(
f
r
a
m
e
_
s
t
a
r
t
_
m
s
)
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
e
a
r
l
y
 
r
e
t
u
r
n
 
s
t
i
l
l
 
d
r
a
w
s
 
t
h
e
 
t
a
c
t
i
c
a
l
 
v
i
e
w
 
(
0
x
0
0
5
5
D
8
4
F
)
.
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
.
t
a
c
t
i
c
a
l
_
c
o
m
p
o
s
i
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
n
o
t
e
_
m
a
i
n
_
t
i
c
k
(
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
m
u
t
 
d
e
c
i
s
i
o
n
 
=
 
d
e
c
i
d
e
_
r
u
n
t
i
m
e
_
p
a
s
s
(
R
u
n
t
i
m
e
P
a
s
s
I
n
p
u
t
s
 
{
 
 
 
 
 
 
 
 
e
x
a
c
t
_
s
t
e
p
:
 
m
a
t
c
h
e
s
!
(
m
o
d
e
,
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
E
x
a
c
t
O
n
e
S
t
e
p
)
,
 
 
 
 
 
 
 
 
w
i
n
d
o
w
_
a
c
t
i
v
e
:
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
_
a
c
t
i
v
e
,
 
 
 
 
 
 
 
 
f
o
c
u
s
_
f
r
o
z
e
n
:
 
s
t
a
t
e
.
f
o
c
u
s
_
f
r
e
e
z
e
_
a
c
t
i
v
e
(
)
,
 
 
 
 
 
 
 
 
s
t
a
r
t
u
p
_
a
d
m
i
t
t
e
d
,
 
 
 
 
 
 
 
 
f
r
a
m
e
_
s
t
e
p
p
i
n
g
,
 
 
 
 
 
 
 
 
p
a
u
s
e
d
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
p
a
u
s
e
d
(
)
,
 
 
 
 
 
 
 
 
s
c
e
n
a
r
i
o
_
p
a
u
s
e
d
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
p
a
u
s
e
d
 
&
&
 
!
r
e
p
l
a
y
i
n
g
,
 
 
 
 
 
 
 
 
m
e
n
u
_
o
p
e
n
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
i
n
_
g
a
m
e
_
m
e
n
u
.
i
s
_
o
p
e
n
(
)
,
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
_
m
o
d
e
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
_
m
o
d
e
(
)
,
 
 
 
 
 
 
 
 
p
a
c
e
r
_
t
i
m
i
n
g
_
a
d
m
i
t
s
,
 
 
 
 
 
 
 
 
n
e
t
w
o
r
k
_
w
a
i
t
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
n
e
t
w
o
r
k
_
w
a
i
t
.
w
a
i
t
i
n
g
(
)
,
 
 
 
 
 
 
 
 
n
e
t
w
o
r
k
_
d
i
a
l
o
g
_
o
p
e
n
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
n
e
t
w
o
r
k
_
w
a
i
t
.
d
i
a
l
o
g
_
o
p
e
n
(
)
,
 
 
 
 
}
)
;
 
 
 
 
i
f
 
r
e
s
u
m
e
_
w
a
i
t
 
{
 
 
 
 
 
 
 
 
/
/
 
N
a
t
i
v
e
 
W
a
i
t
_
F
o
r
_
P
l
a
y
e
r
s
 
i
s
 
i
n
s
i
d
e
 
t
h
e
 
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
t
e
d
 
M
a
i
n
T
i
c
k
.
 
 
 
 
 
 
 
 
/
/
 
P
a
c
i
n
g
 
a
n
d
 
p
a
u
s
e
 
c
a
n
n
o
t
 
r
e
-
a
d
m
i
t
 
t
h
a
t
 
f
r
a
m
e
.
 
B
e
f
o
r
e
0
x
E
A
 
o
p
e
n
s
,
 
 
 
 
 
 
 
 
/
/
 
W
a
i
t
_
F
o
r
_
P
l
a
y
e
r
s
6
4
9
7
F
1
.
.
6
4
9
8
4
D
 
s
t
i
l
l
 
s
e
r
v
i
c
e
s
 
t
a
c
t
i
c
a
l
 
i
n
p
u
t
;
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
e
x
i
s
t
i
n
g
 
d
i
a
l
o
g
 
g
a
t
e
 
a
l
o
n
e
 
s
u
p
p
r
e
s
s
e
s
 
t
h
a
t
 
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
 
w
o
r
k
.
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
r
u
n
_
s
i
m
 
=
 
!
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
l
i
v
e
_
n
e
t
w
o
r
k
 
 
 
 
 
 
 
 
 
 
 
 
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
i
v
e
|
 
l
i
v
e
.
u
s
e
s
_
s
e
q
u
e
n
c
e
d
_
l
o
c
k
s
t
e
p
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
p
a
c
e
r
_
t
i
m
i
n
g
_
a
d
m
i
t
s
;
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
t
i
c
k
_
l
a
n
e
 
=
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
;
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
a
d
m
i
t
t
e
d
_
b
y
_
p
a
c
e
r
 
=
 
m
a
t
c
h
e
s
!
(
m
o
d
e
,
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
W
a
l
l
C
l
o
c
k
 
{
 
.
.
 
}
)
;
 
 
 
 
}
 
 
 
 
i
f
 
r
e
p
l
a
y
i
n
g
 
{
 
 
 
 
 
 
 
 
l
e
t
 
c
a
n
_
a
d
v
a
n
c
e
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
p
l
a
y
b
a
c
k
_
c
a
n
_
a
d
v
a
n
c
e
(
)
;
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
r
u
n
_
s
i
m
 
&
=
 
c
a
n
_
a
d
v
a
n
c
e
;
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
f
r
a
m
e
s
_
r
u
n
n
i
n
g
 
&
=
 
c
a
n
_
a
d
v
a
n
c
e
;
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
 
=
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
/
/
 
C
a
m
e
r
a
 
r
e
m
a
i
n
s
 
a
v
a
i
l
a
b
l
e
 
w
h
e
n
 
t
h
e
 
l
a
s
t
 
r
e
c
o
r
d
e
d
 
f
r
a
m
e
 
i
s
 
f
r
o
z
e
n
.
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
s
c
r
o
l
l
_
i
n
p
u
t
 
=
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
_
a
c
t
i
v
e
 
&
&
 
!
s
t
a
t
e
.
f
o
c
u
s
_
f
r
e
e
z
e
_
a
c
t
i
v
e
(
)
;
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
c
a
m
e
r
a
_
s
c
r
o
l
l
 
=
 
d
e
c
i
s
i
o
n
.
s
c
r
o
l
l
_
i
n
p
u
t
;
 
 
 
 
}
 
 
 
 
i
f
 
f
r
a
m
e
_
s
t
e
p
p
i
n
g
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
d
i
a
g
.
d
e
b
u
g
_
f
r
a
m
e
_
s
t
e
p
_
r
e
q
u
e
s
t
e
d
 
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
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
W
a
l
l
C
l
o
c
k
 
{
 
n
o
w
_
m
s
 
}
 
=
 
m
o
d
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
f
r
a
m
e
_
p
a
c
e
r
.
r
e
a
n
c
h
o
r
(
n
o
w
_
m
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
 
S
c
r
o
l
l
i
n
g
 
r
u
n
s
 
o
n
 
t
h
e
 
c
a
m
e
r
a
'
s
 
o
w
n
 
c
l
o
c
k
 
s
o
 
i
t
s
 
s
p
e
e
d
 
n
e
v
e
r
 
f
o
l
l
o
w
s
 
t
h
e
 
 
 
 
/
/
 
g
a
m
e
 
s
p
e
e
d
.
 
A
 
d
i
a
g
n
o
s
t
i
c
 
s
t
e
p
 
i
s
 
o
n
e
 
e
x
a
c
t
 
p
o
l
l
 
a
n
d
 
r
e
a
d
s
 
n
o
 
w
a
l
l
 
c
l
o
c
k
.
 
 
 
 
l
e
t
 
s
c
r
o
l
l
_
s
t
e
p
s
 
=
 
m
a
t
c
h
 
m
o
d
e
 
{
 
 
 
 
 
 
 
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
W
a
l
l
C
l
o
c
k
 
{
 
.
.
 
}
 
=
>
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
t
a
k
e
_
s
c
r
o
l
l
_
s
t
e
p
s
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
c
a
m
e
r
a
_
s
c
r
o
l
l
,
 
 
 
 
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
f
r
a
m
e
s
_
r
u
n
n
i
n
g
,
 
 
 
 
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
r
u
n
_
s
i
m
,
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
E
x
a
c
t
O
n
e
S
t
e
p
 
i
f
 
d
e
c
i
s
i
o
n
.
s
c
r
o
l
l
_
i
n
p
u
t
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
S
c
r
o
l
l
S
t
e
p
s
:
:
W
h
o
l
e
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
E
x
a
c
t
O
n
e
S
t
e
p
 
=
>
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
S
c
r
o
l
l
S
t
e
p
s
:
:
N
o
n
e
,
 
 
 
 
}
;
 
 
 
 
/
/
 
S
a
m
p
l
e
 
t
h
e
 
g
e
s
t
u
r
e
 
o
n
c
e
,
 
b
e
f
o
r
e
 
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
.
 
A
p
p
l
y
 
i
t
s
 
r
e
q
u
e
s
t
 
a
t
 
t
h
e
 
 
 
 
/
/
 
n
a
t
i
v
e
 
T
a
c
t
i
c
a
l
_
_
A
I
/
p
r
e
-
f
o
l
l
o
w
 
s
e
a
m
,
 
a
f
t
e
r
 
t
h
i
s
 
f
r
a
m
e
'
s
 
b
o
u
n
d
s
 
w
r
i
t
e
r
s
.
 
 
 
 
l
e
t
 
m
o
u
s
e
_
s
c
r
o
l
l
 
=
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
s
a
m
p
l
e
_
m
o
u
s
e
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
d
e
c
i
s
i
o
n
.
s
c
r
o
l
l
_
i
n
p
u
t
,
 
s
c
r
o
l
l
_
s
t
e
p
s
)
;
 
 
 
 
i
f
 
d
e
c
i
s
i
o
n
.
r
u
n
_
s
i
m
 
{
 
 
 
 
 
 
 
 
l
e
t
 
t
i
c
k
_
l
a
n
e
 
=
 
d
e
c
i
s
i
o
n
.
t
i
c
k
_
l
a
n
e
;
 
 
 
 
 
 
 
 
l
e
t
 
r
e
s
u
m
e
 
=
 
i
f
 
r
e
s
u
m
e
_
w
a
i
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
F
r
a
m
e
R
e
s
u
m
e
:
:
N
e
t
w
o
r
k
W
a
i
t
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
F
r
a
m
e
R
e
s
u
m
e
:
:
N
o
n
e
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
i
f
 
d
e
c
i
s
i
o
n
.
a
d
m
i
t
t
e
d
_
b
y
_
p
a
c
e
r
 
&
&
 
!
r
e
s
u
m
e
_
w
a
i
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
M
a
i
n
T
i
c
k
 
a
r
m
s
 
i
t
s
 
t
i
m
e
r
 
b
e
f
o
r
e
 
L
o
g
i
c
;
 
t
i
m
e
 
a
l
r
e
a
d
y
 
s
p
e
n
t
 
i
n
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
W
a
i
t
_
F
o
r
_
P
l
a
y
e
r
s
 
m
u
s
t
 
n
o
t
 
r
e
s
t
a
r
t
 
t
h
a
t
 
i
n
t
e
r
v
a
l
 
o
n
 
c
o
m
p
l
e
t
i
o
n
.
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
l
a
t
f
o
r
m
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
a
m
e
_
p
a
c
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
c
o
r
d
_
a
d
m
i
t
t
e
d
_
f
r
a
m
e
(
f
r
a
m
e
_
s
t
a
r
t
_
m
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
W
h
i
c
h
 
f
r
a
m
e
s
 
g
o
 
t
o
 
t
h
e
 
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
 
t
h
r
e
a
d
:
 
[
`
f
r
a
m
e
_
t
i
c
k
s
_
i
n
l
i
n
e
`
]
 
 
 
 
 
 
 
 
/
/
 
(
d
o
c
s
/
s
i
m
-
t
h
r
e
a
d
.
m
d
)
.
 
 
 
 
 
 
 
 
l
e
t
 
(
g
a
m
e
_
s
p
e
e
d
,
 
n
e
t
w
o
r
k
_
f
p
s
)
 
=
 
l
o
c
a
l
_
p
a
c
i
n
g
_
i
n
p
u
t
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
a
c
e
r
 
=
 
&
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
f
r
a
m
e
_
p
a
c
e
r
;
 
 
 
 
 
 
 
 
l
e
t
 
h
a
s
h
e
s
_
s
t
a
t
e
 
=
 
!
r
e
p
l
a
y
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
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
r
t
|
 
r
t
.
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
.
n
e
x
t
_
f
r
a
m
e
_
h
a
s
h
e
s
_
s
t
a
t
e
(
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
n
o
w
 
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
t
i
m
e
:
:
I
n
s
t
a
n
t
:
:
n
o
w
(
)
;
 
 
 
 
 
 
 
 
/
/
 
O
n
l
i
n
e
,
 
t
h
e
 
r
e
l
a
y
'
s
 
f
r
o
n
t
i
e
r
 
a
n
d
 
t
h
e
 
o
n
l
i
n
e
 
p
a
c
e
r
 
a
d
m
i
t
 
t
h
e
 
n
e
x
t
 
 
 
 
 
 
 
 
/
/
 
f
r
a
m
e
 
(
t
h
e
 
c
a
t
c
h
-
u
p
 
l
o
o
p
 
i
n
 
`
A
p
p
:
:
s
e
r
v
i
c
e
_
m
a
t
c
h
_
r
u
n
t
i
m
e
`
)
.
 
 
 
 
 
 
 
 
l
e
t
 
a
n
o
t
h
e
r
_
p
a
s
s
_
f
o
l
l
o
w
s
 
=
 
m
a
t
c
h
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
l
i
v
e
_
n
e
t
w
o
r
k
 
 
 
 
 
 
 
 
 
 
 
 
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
f
i
l
t
e
r
(
|
l
i
v
e
|
 
l
i
v
e
.
u
s
e
s
_
s
e
q
u
e
n
c
e
d
_
l
o
c
k
s
t
e
p
(
)
 
&
&
 
!
l
i
v
e
.
h
a
s
_
t
e
r
m
i
n
a
l
_
n
e
t
w
o
r
k
_
e
r
r
o
r
(
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
f
r
a
m
e
 
s
t
e
p
 
h
a
s
 
c
l
e
a
r
e
d
 
i
t
s
 
r
e
q
u
e
s
t
 
a
b
o
v
e
;
 
i
t
 
t
i
c
k
s
 
i
n
l
i
n
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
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
i
s
 
a
n
s
w
e
r
s
.
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
l
i
v
e
)
 
=
>
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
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
r
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
e
x
t
_
f
r
a
m
e
 
=
 
r
t
.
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
.
s
e
s
s
i
o
n
(
)
.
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
a
d
d
(
1
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
c
e
r
.
a
n
o
t
h
e
r
_
o
n
l
i
n
e
_
p
a
s
s
_
f
o
l
l
o
w
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
o
w
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
e
x
t
_
f
r
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
i
v
e
.
c
o
m
m
i
t
t
e
d
_
f
r
o
n
t
i
e
r
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
n
l
i
n
e
_
p
a
c
i
n
g
_
i
n
p
u
t
s
(
s
t
a
t
e
,
 
n
e
x
t
_
f
r
a
m
e
,
 
w
a
l
l
_
m
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
p
a
c
e
r
.
a
n
o
t
h
e
r
_
p
a
s
s
_
f
o
l
l
o
w
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
o
w
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
g
a
m
e
_
s
p
e
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
e
t
w
o
r
k
_
f
p
s
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
i
n
l
i
n
e
 
=
 
f
r
a
m
e
_
t
i
c
k
s
_
i
n
l
i
n
e
(
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
_
s
t
e
p
p
i
n
g
 
|
|
 
m
a
t
c
h
e
s
!
(
m
o
d
e
,
 
R
u
n
t
i
m
e
A
d
v
a
n
c
e
M
o
d
e
:
:
E
x
a
c
t
O
n
e
S
t
e
p
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
s
i
m
_
h
o
s
t
:
:
s
i
m
_
t
h
r
e
a
d
_
a
l
w
a
y
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
h
e
s
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
a
n
o
t
h
e
r
_
p
a
s
s
_
f
o
l
l
o
w
s
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
l
e
n
d
_
c
o
s
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
c
e
r
.
e
x
p
e
c
t
e
d
_
f
r
a
m
e
_
c
o
s
t
(
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
d
e
b
u
g
_
f
r
a
m
e
s
 
=
 
i
f
 
!
f
r
a
m
e
_
s
t
e
p
p
i
n
g
 
&
&
 
!
r
e
p
l
a
y
i
n
g
 
&
&
 
d
e
b
u
g
_
s
p
e
e
d
_
a
l
l
o
w
e
d
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
f
r
a
m
e
_
p
a
c
e
r
.
d
e
b
u
g
_
s
p
e
e
d
(
)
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
s
u
b
(
1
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
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
=
 
a
d
v
a
n
c
e
_
o
n
e
_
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
_
f
r
a
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
l
a
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
m
o
u
s
e
_
s
c
r
o
l
l
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
u
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
l
i
n
e
 
|
|
 
d
e
b
u
g
_
f
r
a
m
e
s
 
>
 
0
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
/
/
 
D
e
b
u
g
 
s
p
e
e
d
 
r
u
n
s
 
f
u
r
t
h
e
r
 
f
r
a
m
e
s
 
i
n
 
t
h
i
s
 
p
a
c
e
d
 
p
a
s
s
,
 
e
a
c
h
 
t
h
r
o
u
g
h
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
s
a
m
e
 
f
r
a
m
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
;
 
t
h
e
 
p
a
c
e
r
 
i
n
t
e
r
v
a
l
 
i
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
.
 
 
 
 
 
 
 
 
f
o
r
 
f
r
a
m
e
 
i
n
 
1
.
.
=
d
e
b
u
g
_
f
r
a
m
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
s
t
o
p
p
e
d
 
f
r
a
m
e
'
s
 
w
o
r
l
d
 
m
u
s
t
 
n
o
t
 
r
u
n
 
a
g
a
i
n
.
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
f
r
a
m
e
_
s
t
o
p
p
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
c
e
n
a
r
i
o
_
o
u
t
c
o
m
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
c
e
n
a
r
i
o
_
e
x
i
t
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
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
A
p
p
:
:
l
o
c
a
l
_
o
u
t
c
o
m
e
_
e
x
i
t
_
r
e
a
d
y
(
s
t
a
t
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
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
A
p
p
:
:
h
o
u
s
e
_
o
u
t
c
o
m
e
_
w
a
i
t
_
p
e
n
d
i
n
g
(
s
t
a
t
e
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
e
a
k
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
|
=
 
a
d
v
a
n
c
e
_
o
n
e
_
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
_
f
r
a
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
l
a
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
F
r
a
m
e
R
e
s
u
m
e
:
:
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
l
i
n
e
 
|
|
 
f
r
a
m
e
 
<
 
d
e
b
u
g
_
f
r
a
m
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
O
n
e
 
M
a
i
n
_
T
i
c
k
,
 
o
n
e
 
t
a
c
t
i
c
a
l
 
c
o
m
p
o
s
i
t
e
 
(
R
e
n
d
e
r
F
r
a
m
e
 
0
x
0
0
5
5
D
8
F
2
)
,
 
 
 
 
 
 
 
 
/
/
 
h
o
w
e
v
e
r
 
m
a
n
y
 
f
r
a
m
e
s
 
d
e
b
u
g
 
s
p
e
e
d
 
r
u
n
s
 
i
n
 
t
h
i
s
 
p
a
s
s
.
 
A
 
f
r
a
m
e
 
o
n
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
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
 
t
h
r
e
a
d
 
h
a
s
 
n
o
t
h
i
n
g
 
t
o
 
s
h
o
w
 
y
e
t
:
 
i
t
s
 
c
o
m
p
o
s
i
t
e
 
i
s
 
n
o
t
e
d
 
 
 
 
 
 
 
 
/
/
 
w
h
e
n
 
i
t
 
f
i
n
i
s
h
e
s
 
(
[
`
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
f
r
a
m
e
`
]
)
,
 
s
o
 
i
t
s
 
p
i
c
t
u
r
e
 
i
s
 
 
 
 
 
 
 
 
/
/
 
d
r
a
w
n
 
o
n
c
e
,
 
n
o
t
 
o
n
c
e
 
n
o
w
 
a
n
d
 
a
g
a
i
n
 
t
h
e
n
.
 
 
 
 
 
 
 
 
i
f
 
!
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
i
s
_
l
e
n
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
a
c
t
i
c
a
l
_
c
o
m
p
o
s
i
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
o
t
e
_
m
a
i
n
_
t
i
c
k
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
s
y
n
c
_
m
u
l
t
i
p
l
a
y
e
r
_
p
a
u
s
e
_
c
l
o
c
k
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
)
;
 
 
 
 
 
 
 
 
i
f
 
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
A
p
p
:
:
h
o
u
s
e
_
o
u
t
c
o
m
e
_
w
a
i
t
_
p
e
n
d
i
n
g
(
s
t
a
t
e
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
 
 
 
 
 
 
 
 
i
f
 
s
u
p
e
r
:
:
n
e
t
w
o
r
k
_
f
a
i
l
u
r
e
:
:
p
e
n
d
i
n
g
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
n
e
t
w
o
r
k
_
f
a
i
l
u
r
e
:
:
s
h
o
w
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
/
/
 
A
 
f
r
a
m
e
 
s
e
n
t
 
t
o
 
t
h
e
 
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
 
t
h
r
e
a
d
 
h
a
s
 
n
o
 
r
e
s
u
l
t
 
y
e
t
:
 
t
h
e
 
p
a
s
s
 
 
 
 
 
 
 
 
/
/
 
t
h
a
t
 
f
i
n
i
s
h
e
s
 
i
t
 
d
o
e
s
 
t
h
i
s
 
(
[
`
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
f
r
a
m
e
`
]
)
.
 
 
 
 
 
 
 
 
i
f
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
|
|
 
!
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
i
s
_
l
e
n
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
a
f
t
e
r
_
f
r
a
m
e
(
s
t
a
t
e
,
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
e
l
s
e
 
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
r
e
q
u
e
s
t
)
 
=
 
m
o
u
s
e
_
s
c
r
o
l
l
 
{
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
c
o
m
m
i
t
_
c
a
m
e
r
a
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
r
e
q
u
e
s
t
)
;
 
 
 
 
}
 
 
 
 
a
f
t
e
r
_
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
_
p
a
s
s
(
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
,
 
 
 
 
 
 
 
 
m
a
i
n
_
t
i
c
k
_
p
u
m
p
s
_
a
u
d
i
o
,
 
 
 
 
 
 
 
 
s
c
r
o
l
l
_
s
t
e
p
s
,
 
 
 
 
 
 
 
 
r
e
p
l
a
y
i
n
g
,
 
 
 
 
)
}
/
/
/
 
T
h
e
 
c
l
i
e
n
t
 
w
o
r
k
 
t
h
a
t
 
f
o
l
l
o
w
s
 
o
n
e
 
f
r
a
m
e
'
s
 
r
e
s
u
l
t
,
 
c
o
m
m
i
t
t
e
d
 
o
r
 
n
o
t
.
f
n
 
a
f
t
e
r
_
f
r
a
m
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
:
 
b
o
o
l
)
 
{
 
 
 
 
#
[
c
f
g
(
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
l
e
m
e
t
r
y
-
d
a
s
h
b
o
a
r
d
"
)
]
 
 
 
 
i
f
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
&
&
 
s
t
a
t
e
.
d
i
a
g
.
t
e
l
e
m
e
t
r
y
_
a
c
t
i
v
e
(
)
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
t
e
l
e
m
e
t
r
y
_
t
i
c
k
_
r
a
t
e
.
r
e
c
o
r
d
(
I
n
s
t
a
n
t
:
:
n
o
w
(
)
)
;
 
 
 
 
}
 
 
 
 
i
f
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
{
 
 
 
 
 
 
 
 
/
/
 
H
o
u
s
e
4
F
9
2
E
2
'
s
 
s
t
r
i
p
 
p
a
s
s
 
r
e
a
c
h
e
s
 
t
h
i
s
 
f
r
a
m
e
 
a
s
 
a
 
p
e
n
d
i
n
g
 
 
 
 
 
 
 
 
/
/
 
r
e
c
h
e
c
k
;
 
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
 
m
u
s
t
 
n
o
t
 
w
a
i
t
 
f
o
r
 
t
h
e
 
n
e
x
t
 
p
l
a
y
e
r
 
i
n
p
u
t
.
 
 
 
 
 
 
 
 
l
e
t
 
r
e
c
h
e
c
k
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
d
e
b
a
r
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
 
 
 
 
 
 
 
 
 
 
 
 
.
c
a
m
e
o
_
r
e
c
h
e
c
k
_
p
e
n
d
i
n
g
(
)
;
 
 
 
 
 
 
 
 
/
/
 
N
a
t
i
v
e
 
S
t
r
i
p
 
A
I
6
A
8
C
F
3
 
r
e
q
u
e
s
t
s
 
r
e
d
r
a
w
 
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
 
t
h
e
 
a
u
t
h
o
r
e
d
 
 
 
 
 
 
 
 
/
/
 
f
l
a
s
h
 
w
i
n
d
o
w
,
 
e
v
e
n
 
w
i
t
h
 
n
o
 
i
n
p
u
t
.
 
R
e
u
s
e
 
t
h
e
 
o
n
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
 
o
w
n
e
r
 
 
 
 
 
 
 
 
/
/
 
o
n
l
y
 
i
n
 
t
h
e
s
e
 
w
i
n
d
o
w
s
;
 
o
r
d
i
n
a
r
y
 
i
d
l
e
 
t
i
c
k
s
 
d
o
 
n
o
t
 
e
n
u
m
e
r
a
t
e
 
c
a
m
e
o
s
.
 
 
 
 
 
 
 
 
l
e
t
 
f
l
a
s
h
i
n
g
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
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
r
u
n
t
i
m
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
d
e
b
a
r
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
a
m
e
o
_
r
e
d
r
a
w
_
r
e
q
u
e
s
t
e
d
(
r
u
n
t
i
m
e
.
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
.
s
e
s
s
i
o
n
(
)
.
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
(
)
 
a
s
 
i
3
2
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
/
/
 
S
t
r
i
p
D
r
a
w
6
A
9
5
4
0
 
a
s
k
s
 
e
a
c
h
 
e
n
t
r
y
'
s
 
a
v
a
i
l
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
 
F
a
c
t
o
r
y
 
w
h
i
l
e
 
d
r
a
w
i
n
g
,
 
s
o
 
t
h
e
 
d
r
a
w
n
 
s
t
a
t
e
 
f
o
l
l
o
w
s
 
t
h
e
 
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
 
n
o
 
p
a
s
s
,
 
i
n
p
u
t
 
o
r
 
f
l
a
s
h
 
w
i
n
d
o
w
 
r
e
b
u
i
l
t
 
t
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
 
 
 
 
 
 
 
 
/
/
 
t
h
i
s
 
f
r
a
m
e
.
 
 
 
 
 
 
 
 
i
f
 
r
e
c
h
e
c
k
 
|
|
 
f
l
a
s
h
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
r
e
b
u
i
l
t
 
v
i
e
w
 
t
a
k
e
s
 
t
h
e
 
s
a
m
e
 
d
r
a
w
n
 
s
t
a
t
e
.
 
 
 
 
 
 
 
 
 
 
 
 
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
s
i
d
e
b
a
r
_
r
e
n
d
e
r
:
:
r
e
f
r
e
s
h
_
s
i
d
e
b
a
r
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
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
s
i
d
e
b
a
r
_
r
e
n
d
e
r
:
:
r
e
f
r
e
s
h
_
s
i
d
e
b
a
r
_
c
a
m
e
o
_
d
r
a
w
_
s
t
a
t
e
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
#
[
c
f
g
(
f
e
a
t
u
r
e
 
=
 
"
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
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
s
w
_
s
i
d
e
b
a
r
:
:
r
e
f
r
e
s
h
_
d
r
a
w
_
s
t
a
t
e
(
s
t
a
t
e
)
;
 
 
 
 
}
}
/
/
/
 
F
i
n
i
s
h
 
t
h
e
 
f
r
a
m
e
 
t
h
e
 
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
 
t
h
r
e
a
d
 
r
a
n
 
s
i
n
c
e
 
t
h
e
 
l
a
s
t
 
p
a
s
s
:
 
i
t
s
 
t
a
i
l
,
/
/
/
 
t
h
e
n
 
t
h
e
 
c
l
i
e
n
t
 
w
o
r
k
 
t
h
a
t
 
f
o
l
l
o
w
s
 
a
 
f
r
a
m
e
.
 
E
v
e
r
y
 
p
a
s
s
 
s
t
a
r
t
s
 
w
i
t
h
 
i
t
,
 
s
o
/
/
/
 
p
a
u
s
e
 
s
e
r
v
i
c
e
,
 
e
x
i
t
 
r
o
u
t
i
n
g
,
 
m
e
n
u
s
 
a
n
d
 
s
a
v
e
s
 
r
e
a
d
 
a
 
w
o
r
l
d
 
w
h
o
s
e
 
l
a
s
t
 
t
i
c
k
/
/
/
 
t
h
e
 
c
l
i
e
n
t
 
h
a
s
 
f
u
l
l
y
 
t
a
k
e
n
.
 
N
o
t
h
i
n
g
 
h
a
p
p
e
n
s
 
w
h
e
n
 
n
o
 
t
i
c
k
 
i
s
 
o
u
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
 
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
f
r
a
m
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
l
e
t
 
S
o
m
e
(
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
)
 
=
 
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
t
i
c
k
(
s
t
a
t
e
,
 
N
o
n
e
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
;
 
 
 
 
}
;
 
 
 
 
/
/
 
A
s
 
a
f
t
e
r
 
a
n
 
i
n
l
i
n
e
 
f
r
a
m
e
:
 
a
n
 
o
u
t
c
o
m
e
 
w
a
i
t
 
o
r
 
a
 
f
a
i
l
u
r
e
 
h
o
l
d
s
 
t
h
e
 
r
e
s
t
.
 
 
 
 
i
f
 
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
A
p
p
:
:
h
o
u
s
e
_
o
u
t
c
o
m
e
_
w
a
i
t
_
p
e
n
d
i
n
g
(
s
t
a
t
e
)
 
|
|
 
s
u
p
e
r
:
:
n
e
t
w
o
r
k
_
f
a
i
l
u
r
e
:
:
p
e
n
d
i
n
g
(
s
t
a
t
e
)
 
 
 
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
}
 
 
 
 
a
f
t
e
r
_
f
r
a
m
e
(
s
t
a
t
e
,
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
)
;
 
 
 
 
/
/
 
W
h
a
t
 
t
h
e
 
p
a
s
s
 
t
h
a
t
 
a
d
m
i
t
t
e
d
 
t
h
e
 
f
r
a
m
e
 
l
e
f
t
 
t
o
 
i
t
s
 
r
e
s
u
l
t
:
 
t
h
e
 
 
 
 
/
/
 
M
a
i
n
_
T
i
c
k
'
s
 
t
a
c
t
i
c
a
l
 
c
o
m
p
o
s
i
t
e
,
 
a
n
d
 
i
t
s
 
a
u
d
i
o
 
p
u
m
p
 
a
f
t
e
r
 
L
o
g
i
c
 
 
 
 
/
/
 
(
`
0
x
0
0
5
5
D
E
4
A
`
)
,
 
s
o
 
t
h
e
 
t
i
c
k
'
s
 
s
o
u
n
d
s
 
s
t
a
r
t
 
n
o
w
 
a
n
d
 
n
o
t
 
w
h
e
n
 
t
h
e
 
n
e
x
t
 
 
 
 
/
/
 
f
r
a
m
e
 
i
s
 
a
d
m
i
t
t
e
d
.
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
.
t
a
c
t
i
c
a
l
_
c
o
m
p
o
s
i
t
e
 
 
 
 
 
 
 
 
.
n
o
t
e
_
m
a
i
n
_
t
i
c
k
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
i
m
:
:
d
r
a
i
n
_
s
o
u
n
d
_
e
v
e
n
t
s
(
s
t
a
t
e
)
;
 
 
 
 
i
f
 
m
a
i
n
_
t
i
c
k
_
o
w
n
s
_
a
u
d
i
o
_
p
u
m
p
(
s
t
a
t
e
,
 
t
r
u
e
)
 
{
 
 
 
 
 
 
 
 
p
u
m
p
_
a
u
d
i
o
_
s
e
r
v
i
c
e
(
s
t
a
t
e
,
 
s
u
p
e
r
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
)
;
 
 
 
 
}
}
/
/
/
 
A
 
p
a
s
s
 
t
h
a
t
 
f
i
n
d
s
 
a
 
t
i
c
k
 
s
t
i
l
l
 
o
n
 
t
h
e
 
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
 
t
h
r
e
a
d
/
/
/
 
(
d
o
c
s
/
s
i
m
-
t
h
r
e
a
d
.
m
d
)
:
 
i
t
 
a
d
m
i
t
s
 
n
o
 
f
r
a
m
e
,
 
a
s
 
a
 
p
a
s
s
 
t
h
e
 
p
a
c
e
r
 
d
o
e
s
 
n
o
t
/
/
/
 
a
d
m
i
t
,
 
a
n
d
 
t
a
k
e
s
 
n
o
t
h
i
n
g
 
f
r
o
m
 
t
h
e
 
w
o
r
l
d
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
 
f
r
a
m
e
 
p
u
b
l
i
s
h
e
d
 
f
o
r
/
/
/
 
t
h
e
 
t
i
c
k
.
 
T
h
e
 
c
a
m
e
r
a
 
t
a
k
e
s
 
t
h
e
 
s
t
e
p
s
 
i
t
s
 
o
w
n
 
c
l
o
c
k
 
o
w
e
s
,
 
s
o
 
s
c
r
o
l
l
i
n
g
/
/
/
 
k
e
e
p
s
 
t
h
e
 
p
i
c
t
u
r
e
 
r
a
t
e
 
h
o
w
e
v
e
r
 
l
o
n
g
 
t
h
e
 
t
i
c
k
 
t
a
k
e
s
,
 
a
n
d
 
t
h
e
 
p
e
r
-
p
a
s
s
/
/
/
 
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
 
s
e
r
v
i
c
e
s
 
r
u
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
 
s
e
r
v
i
c
e
_
b
e
s
i
d
e
_
t
i
c
k
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
i
f
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
s
c
r
e
e
n
 
!
=
 
G
a
m
e
S
c
r
e
e
n
:
:
I
n
G
a
m
e
 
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
 
r
e
p
l
a
y
i
n
g
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
i
s
_
r
e
p
l
a
y
_
p
l
a
y
b
a
c
k
(
)
;
 
 
 
 
l
e
t
 
s
c
e
n
a
r
i
o
_
p
a
u
s
e
d
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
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
r
t
|
 
r
t
.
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
.
s
e
s
s
i
o
n
(
)
.
s
c
e
n
a
r
i
o
_
p
a
u
s
e
d
(
)
)
;
 
 
 
 
l
e
t
 
d
e
c
i
s
i
o
n
 
=
 
d
e
c
i
d
e
_
r
u
n
t
i
m
e
_
p
a
s
s
(
R
u
n
t
i
m
e
P
a
s
s
I
n
p
u
t
s
 
{
 
 
 
 
 
 
 
 
e
x
a
c
t
_
s
t
e
p
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
w
i
n
d
o
w
_
a
c
t
i
v
e
:
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
_
a
c
t
i
v
e
,
 
 
 
 
 
 
 
 
f
o
c
u
s
_
f
r
o
z
e
n
:
 
s
t
a
t
e
.
f
o
c
u
s
_
f
r
e
e
z
e
_
a
c
t
i
v
e
(
)
,
 
 
 
 
 
 
 
 
s
t
a
r
t
u
p
_
a
d
m
i
t
t
e
d
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
t
a
r
t
u
p
.
a
d
m
i
t
s
_
o
r
d
i
n
a
r
y
_
t
i
c
k
(
)
,
 
 
 
 
 
 
 
 
f
r
a
m
e
_
s
t
e
p
p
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
 
 
 
 
 
 
 
 
p
a
u
s
e
d
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
p
a
u
s
e
d
(
)
,
 
 
 
 
 
 
 
 
s
c
e
n
a
r
i
o
_
p
a
u
s
e
d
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
p
a
u
s
e
d
 
&
&
 
!
r
e
p
l
a
y
i
n
g
,
 
 
 
 
 
 
 
 
m
e
n
u
_
o
p
e
n
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
i
n
_
g
a
m
e
_
m
e
n
u
.
i
s
_
o
p
e
n
(
)
,
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
_
m
o
d
e
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
_
m
o
d
e
(
)
,
 
 
 
 
 
 
 
 
p
a
c
e
r
_
t
i
m
i
n
g
_
a
d
m
i
t
s
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
n
e
t
w
o
r
k
_
w
a
i
t
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
n
e
t
w
o
r
k
_
w
a
i
t
.
w
a
i
t
i
n
g
(
)
,
 
 
 
 
 
 
 
 
n
e
t
w
o
r
k
_
d
i
a
l
o
g
_
o
p
e
n
:
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
n
e
t
w
o
r
k
_
w
a
i
t
.
d
i
a
l
o
g
_
o
p
e
n
(
)
,
 
 
 
 
}
)
;
 
 
 
 
l
e
t
 
s
c
r
o
l
l
_
s
t
e
p
s
 
=
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
t
a
k
e
_
s
c
r
o
l
l
_
s
t
e
p
s
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
,
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
c
a
m
e
r
a
_
s
c
r
o
l
l
,
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
f
r
a
m
e
s
_
r
u
n
n
i
n
g
,
 
 
 
 
 
 
 
 
f
a
l
s
e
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
r
e
q
u
e
s
t
)
 
=
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
s
a
m
p
l
e
_
m
o
u
s
e
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
d
e
c
i
s
i
o
n
.
s
c
r
o
l
l
_
i
n
p
u
t
,
 
s
c
r
o
l
l
_
s
t
e
p
s
)
 
 
 
 
{
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
c
o
m
m
i
t
_
c
a
m
e
r
a
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
r
e
q
u
e
s
t
)
;
 
 
 
 
}
 
 
 
 
/
/
 
A
 
h
e
l
d
 
k
e
y
 
r
e
l
e
a
s
e
 
h
a
s
 
n
o
t
 
r
e
a
c
h
e
d
 
t
h
e
 
k
e
y
s
 
y
e
t
:
 
a
n
 
a
r
r
o
w
 
i
t
 
l
e
t
s
 
g
o
 
 
 
 
/
/
 
m
u
s
t
 
n
o
t
 
k
e
e
p
 
s
c
r
o
l
l
i
n
g
 
u
n
t
i
l
 
t
h
e
 
t
i
c
k
 
i
s
 
b
a
c
k
.
 
 
 
 
l
e
t
 
k
e
y
b
o
a
r
d
_
s
t
e
p
s
 
=
 
i
f
 
s
t
a
t
e
.
p
l
a
t
f
o
r
m
.
w
i
n
d
o
w
_
e
v
e
n
t
s
_
h
e
l
d
 
{
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
S
c
r
o
l
l
S
t
e
p
s
:
:
N
o
n
e
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
s
c
r
o
l
l
_
s
t
e
p
s
 
 
 
 
}
;
 
 
 
 
a
f
t
e
r
_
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
_
p
a
s
s
(
s
t
a
t
e
,
 
d
e
c
i
s
i
o
n
,
 
f
a
l
s
e
,
 
k
e
y
b
o
a
r
d
_
s
t
e
p
s
,
 
r
e
p
l
a
y
i
n
g
)
;
}
/
/
/
 
M
o
v
e
 
t
h
e
 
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
'
s
 
p
e
n
d
i
n
g
 
r
a
d
a
r
-
t
e
r
r
a
i
n
 
m
a
r
k
s
 
i
n
t
o
 
t
h
e
 
m
i
n
i
m
a
p
'
s
/
/
/
 
b
a
c
k
l
o
g
.
 
W
i
t
h
o
u
t
 
a
 
m
i
n
i
m
a
p
 
t
h
e
y
 
s
t
a
y
 
w
i
t
h
 
t
h
e
 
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
 
d
r
a
i
n
_
r
a
d
a
r
_
t
e
r
r
a
i
n
_
m
a
r
k
s
(
m
a
t
c
h
_
s
t
a
t
e
:
 
&
m
u
t
 
s
u
p
e
r
:
:
s
t
a
t
e
:
:
M
a
t
c
h
S
t
a
t
e
)
 
{
 
 
 
 
l
e
t
 
S
o
m
e
(
m
i
n
i
m
a
p
)
 
=
 
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
m
i
n
i
m
a
p
.
a
s
_
m
u
t
(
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
;
 
 
 
 
}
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
c
e
l
l
s
)
 
=
 
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
t
a
k
e
_
r
a
d
a
r
_
t
e
r
r
a
i
n
_
m
a
r
k
s
(
)
 
{
 
 
 
 
 
 
 
 
m
i
n
i
m
a
p
.
q
u
e
u
e
_
r
a
d
a
r
_
t
e
r
r
a
i
n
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
 
e
v
e
r
y
 
p
a
s
s
 
d
o
e
s
 
a
f
t
e
r
 
i
t
s
 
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
e
p
,
 
w
h
e
t
h
e
r
 
o
r
 
n
o
t
 
a
 
f
r
a
m
e
/
/
/
 
r
a
n
.
f
n
 
a
f
t
e
r
_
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
_
p
a
s
s
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
d
e
c
i
s
i
o
n
:
 
R
u
n
t
i
m
e
P
a
s
s
D
e
c
i
s
i
o
n
,
 
 
 
 
m
a
i
n
_
t
i
c
k
_
p
u
m
p
s
_
a
u
d
i
o
:
 
b
o
o
l
,
 
 
 
 
s
c
r
o
l
l
_
s
t
e
p
s
:
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
S
c
r
o
l
l
S
t
e
p
s
,
 
 
 
 
r
e
p
l
a
y
i
n
g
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
    // The frame answers for the view this pass shows: the camera and the
    // pass-by window around it, published after the scroll, so the next
    // capture answers for the view the next draw shows.
    let camera = [
        state.match_state.input.camera_x,
        state.match_state.input.camera_y,
    ];
    let window = crate::app::presentation::instances::PassByWindow::of(state, None);
    state.match_state.sim_runtime.set_view(camera, window);
 
 
 
 
/
/
 
M
a
i
n
T
h
r
o
t
t
l
e
5
5
E
3
3
B
 
p
u
b
l
i
s
h
e
s
 
L
o
g
i
c
 
v
i
s
i
t
s
 
p
e
r
6
0
 
w
a
l
l
-
c
l
o
c
k
 
b
u
c
k
e
t
s
,
 
 
 
 
/
/
 
i
n
c
l
u
d
i
n
g
 
t
h
e
 
p
a
t
h
 
w
h
e
r
e
 
t
h
e
 
p
a
c
e
r
 
a
d
m
i
t
t
e
d
 
n
o
 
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
 
f
r
a
m
e
.
 
 
 
 
l
e
t
 
w
a
l
l
_
m
s
 
=
 
s
t
a
t
e
.
r
a
d
a
r
_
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
_
m
s
(
)
;
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
.
d
e
t
a
i
l
 
 
 
 
 
 
 
 
.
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
t
h
r
o
t
t
l
e
_
t
a
i
l
(
w
a
l
l
_
m
s
)
;
 
 
 
 
/
/
 
O
r
d
e
r
e
d
 
n
a
t
i
v
e
 
s
o
u
r
c
e
/
g
l
o
b
a
l
 
o
p
e
r
a
t
i
o
n
s
 
w
e
r
e
 
a
p
p
l
i
e
d
 
w
i
t
h
 
t
h
e
 
f
r
a
m
e
 
 
 
 
/
/
 
o
u
t
p
u
t
;
 
t
h
e
y
 
a
l
o
n
e
 
r
e
l
i
g
h
t
 
c
e
l
l
s
.
 
F
o
l
l
o
w
 
t
h
e
 
d
e
t
a
i
l
 
o
p
t
i
o
n
.
 
 
 
 
r
e
f
r
e
s
h
_
c
e
l
l
_
l
i
g
h
t
i
n
g
(
s
t
a
t
e
)
;
 
 
 
 
l
e
t
 
s
i
d
e
b
a
r
_
v
i
s
i
t
s
 
=
 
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
s
i
d
e
b
a
r
_
g
a
d
g
e
t
s
:
:
c
u
r
r
e
n
t
_
s
i
d
e
b
a
r
_
a
c
t
i
o
n
_
v
i
s
i
t
s
(
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
d
e
c
i
s
i
o
n
.
s
i
d
e
b
a
r
_
a
c
t
i
o
n
,
 
 
 
 
)
;
 
 
 
 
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
i
m
:
:
u
p
d
a
t
e
_
p
o
w
e
r
_
b
a
r
_
a
n
i
m
(
s
t
a
t
e
,
 
w
a
l
l
_
m
s
,
 
s
i
d
e
b
a
r
_
v
i
s
i
t
s
)
;
 
 
 
 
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
s
i
d
e
b
a
r
_
r
e
n
d
e
r
:
:
a
d
v
a
n
c
e
_
s
i
d
e
b
a
r
_
c
r
e
d
i
t
s
(
s
t
a
t
e
,
 
s
i
d
e
b
a
r
_
v
i
s
i
t
s
)
;
 
 
 
 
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
s
i
d
e
b
a
r
_
g
a
d
g
e
t
s
:
:
u
p
d
a
t
e
_
s
i
d
e
b
a
r
_
g
a
d
g
e
t
_
s
t
a
t
e
(
s
t
a
t
e
,
 
s
i
d
e
b
a
r
_
v
i
s
i
t
s
)
;
 
 
 
 
/
/
 
P
e
r
-
f
r
a
m
e
 
g
a
d
g
e
t
 
i
d
l
e
 
t
i
c
k
 
(
G
2
2
 
r
o
w
s
 
2
/
3
 
d
r
a
g
-
o
f
f
/
d
r
a
g
-
b
a
c
k
 
t
r
a
c
k
i
n
g
)
.
 
 
 
 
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
i
n
p
u
t
:
:
g
a
d
g
e
t
_
i
n
p
u
t
:
:
i
d
l
e
_
t
i
c
k
(
s
t
a
t
e
)
;
 
 
 
 
/
/
 
T
h
e
 
a
u
d
i
o
 
s
e
r
v
i
c
e
 
i
s
 
N
O
T
 
g
a
t
e
d
 
o
n
 
t
h
e
 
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
.
 
g
a
m
e
m
d
'
s
 
 
 
 
/
/
 
`
A
u
d
i
o
S
y
s
t
e
m
:
:
P
u
m
p
 
@
 
0
x
0
0
4
0
6
F
7
0
`
 
h
a
n
g
s
 
o
f
f
 
`
N
e
t
w
o
r
k
_
S
e
r
v
i
c
e
L
o
o
p
 
@
 
 
 
 
/
/
 
0
x
0
0
4
8
D
0
8
0
`
,
 
w
h
o
s
e
 
c
a
l
l
e
r
s
 
i
n
c
l
u
d
e
 
`
M
a
i
n
_
T
i
c
k
`
 
i
t
s
e
l
f
 
(
o
f
f
l
i
n
e
,
 
t
h
e
 
 
 
 
/
/
 
r
u
n
n
i
n
g
 
m
a
t
c
h
'
s
:
 
`
m
a
i
n
_
t
i
c
k
_
o
w
n
s
_
a
u
d
i
o
_
p
u
m
p
`
)
,
 
t
h
e
 
n
e
t
w
o
r
k
 
m
o
d
e
s
'
 
 
 
 
/
/
 
`
M
a
i
n
:
:
T
h
r
o
t
t
l
e
F
r
a
m
e
 
@
 
0
x
0
0
5
5
E
1
6
0
`
,
 
`
P
r
o
c
e
s
s
M
o
d
a
l
S
e
r
v
i
c
e
P
u
m
p
 
@
 
 
 
 
/
/
 
0
x
0
0
6
2
3
1
2
0
`
,
 
t
h
e
 
H
o
u
s
e
 
a
n
d
 
G
a
m
e
E
x
i
t
 
w
a
i
t
s
 
a
n
d
 
`
S
h
e
l
l
D
i
a
l
o
g
:
:
R
u
n
U
n
t
i
l
R
e
s
u
l
t
 
 
 
 
/
/
 
@
 
0
x
0
0
6
0
D
3
8
0
`
,
 
s
o
 
t
h
e
 
s
o
u
n
d
 
a
r
b
i
t
e
r
,
 
t
h
e
 
E
V
A
 
q
u
e
u
e
 
a
n
d
 
`
T
h
e
m
e
C
l
a
s
s
:
:
A
I
`
 
 
 
 
/
/
 
k
e
e
p
 
r
u
n
n
i
n
g
 
b
e
h
i
n
d
 
a
 
p
a
u
s
e
,
 
a
n
 
o
p
e
n
 
m
e
n
u
 
a
n
d
 
a
 
l
o
a
d
i
n
g
 
s
c
r
e
e
n
 
a
l
i
k
e
.
 
 
 
 
/
/
 
P
a
u
s
e
 
i
s
 
e
x
p
r
e
s
s
e
d
 
s
e
p
a
r
a
t
e
l
y
,
 
b
y
 
s
u
s
p
e
n
d
i
n
g
 
t
h
e
 
e
v
e
n
t
s
 
a
n
d
 
s
t
o
p
p
i
n
g
 
t
h
e
 
 
 
 
/
/
 
p
l
a
y
i
n
g
 
c
h
a
n
n
e
l
s
 
(
`
G
a
m
e
P
a
u
s
e
:
:
E
n
t
e
r
 
@
 
0
x
0
0
4
0
6
F
0
0
`
)
.
 
 
 
 
/
/
 
`
T
h
e
m
e
C
l
a
s
s
:
:
A
I
`
 
i
t
s
e
l
f
 
r
u
n
s
 
f
r
o
m
 
`
p
u
m
p
_
a
u
d
i
o
_
s
e
r
v
i
c
e
`
 
o
n
 
e
v
e
r
y
 
s
c
r
e
e
n
;
 
 
 
 
/
/
 
o
n
l
y
 
`
M
a
i
n
_
T
i
c
k
 
@
 
0
x
0
0
5
5
D
3
6
0
`
'
s
 
s
c
e
n
a
r
i
o
-
r
u
n
n
i
n
g
 
h
e
a
d
 
r
u
l
e
 
(
r
e
t
a
i
n
e
d
 
=
=
 
 
 
 
/
/
 
-
1
 
-
>
 
`
Q
u
e
u
e
_
S
o
n
g
(
-
2
)
`
;
 
`
I
n
G
a
m
e
M
u
s
i
c
 
=
=
 
0
`
 
-
>
 
`
S
t
o
p
(
1
)
`
 
+
 
`
Q
u
e
u
e
(
-
3
)
`
)
 
 
 
 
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
 
i
n
-
g
a
m
e
 
f
r
a
m
e
.
 
 
 
 
l
e
t
 
m
u
s
i
c
_
n
o
w
_
m
s
 
=
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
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
i
m
:
:
d
r
a
i
n
_
s
o
u
n
d
_
e
v
e
n
t
s
(
s
t
a
t
e
)
;
 
 
 
 
l
e
t
 
i
n
_
g
a
m
e
_
m
u
s
i
c
 
=
 
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
.
i
n
_
g
a
m
e
_
m
u
s
i
c
;
 
 
 
 
s
t
a
t
e
.
a
u
d
i
o
.
m
a
i
n
_
t
i
c
k
_
t
h
e
m
e
(
i
n
_
g
a
m
e
_
m
u
s
i
c
,
 
m
u
s
i
c
_
n
o
w
_
m
s
)
;
 
 
 
 
/
/
 
M
a
i
n
_
T
i
c
k
'
s
 
N
e
t
w
o
r
k
_
S
e
r
v
i
c
e
L
o
o
p
 
a
f
t
e
r
 
L
o
g
i
c
 
(
`
0
x
0
0
5
5
D
E
4
A
`
)
.
 
L
o
g
i
c
'
s
 
 
 
 
/
/
 
s
o
u
n
d
s
 
r
e
a
c
h
 
t
h
e
 
a
r
b
i
t
e
r
 
i
n
 
t
h
e
 
d
r
a
i
n
 
a
b
o
v
e
,
 
s
o
 
t
h
e
y
 
s
t
a
r
t
 
i
n
 
t
h
i
s
 
 
 
 
/
/
 
s
a
m
e
 
M
a
i
n
_
T
i
c
k
,
 
a
s
 
n
a
t
i
v
e
'
s
 
d
i
r
e
c
t
 
s
u
b
m
i
s
s
i
o
n
s
 
d
o
.
 
A
 
f
r
a
m
e
 
o
n
 
t
h
e
 
 
 
 
/
/
 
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
 
t
h
r
e
a
d
 
h
a
s
 
d
e
l
i
v
e
r
e
d
 
n
o
n
e
 
y
e
t
:
 
i
t
s
 
p
u
m
p
 
r
u
n
s
 
w
h
e
n
 
i
t
 
 
 
 
/
/
 
f
i
n
i
s
h
e
s
 
(
[
`
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
f
r
a
m
e
`
]
)
.
 
 
 
 
i
f
 
d
e
c
i
s
i
o
n
.
r
u
n
_
s
i
m
 
&
&
 
m
a
i
n
_
t
i
c
k
_
p
u
m
p
s
_
a
u
d
i
o
 
&
&
 
!
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
i
s
_
l
e
n
t
(
)
 
{
 
 
 
 
 
 
 
 
p
u
m
p
_
a
u
d
i
o
_
s
e
r
v
i
c
e
(
s
t
a
t
e
,
 
m
u
s
i
c
_
n
o
w
_
m
s
)
;
 
 
 
 
}
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
q
u
e
u
e
_
k
e
y
b
o
a
r
d
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
s
c
r
o
l
l
_
s
t
e
p
s
)
;
 
 
 
 
i
f
 
d
e
c
i
s
i
o
n
.
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
 
|
|
 
r
e
p
l
a
y
i
n
g
 
{
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
a
n
i
m
a
t
e
_
z
o
o
m
(
s
t
a
t
e
)
;
 
 
 
 
}
 
 
 
 
i
f
 
d
e
c
i
s
i
o
n
.
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
 
{
 
 
 
 
 
 
 
 
u
p
d
a
t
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
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
(
s
t
a
t
e
,
 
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
C
e
n
t
r
e
:
:
T
a
c
t
i
c
a
l
)
;
 
 
 
 
}
 
 
 
 
d
e
c
i
s
i
o
n
.
r
u
n
_
s
i
m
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
 
a
n
 
a
d
m
i
t
t
e
d
 
f
r
a
m
e
 
t
i
c
k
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
 
i
n
s
t
e
a
d
 
o
f
 
g
o
i
n
g
 
t
o
 
t
h
e
/
/
/
 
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
 
t
h
r
e
a
d
 
(
d
o
c
s
/
s
i
m
-
t
h
r
e
a
d
.
m
d
)
.
 
A
 
f
r
a
m
e
 
g
o
e
s
 
o
n
l
y
 
w
h
e
n
 
t
h
a
t
 
s
a
v
e
s
/
/
/
 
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
 
t
i
m
e
:
 
o
n
e
 
e
x
p
e
c
t
e
d
 
t
o
 
c
o
s
t
 
l
e
s
s
 
h
e
r
e
 
t
h
a
n
 
t
h
e
 
l
a
s
t
 
l
e
n
t
 
o
n
e
/
/
/
 
d
i
d
 
(
`
l
e
n
d
_
c
o
s
t
`
:
 
i
t
s
 
c
o
p
y
,
 
d
r
o
p
 
a
n
d
 
a
n
y
 
w
a
i
t
)
 
t
i
c
k
s
 
i
n
l
i
n
e
.
 
A
 
f
r
a
m
e
 
t
h
a
t
/
/
/
 
a
n
o
t
h
e
r
 
p
a
s
s
 
o
f
 
t
h
e
 
s
e
r
v
i
c
e
 
f
o
l
l
o
w
s
 
(
`
a
n
o
t
h
e
r
_
p
a
s
s
_
f
o
l
l
o
w
s
`
)
 
t
i
c
k
s
 
i
n
l
i
n
e
/
/
/
 
t
o
o
 
u
n
l
e
s
s
 
l
e
n
d
i
n
g
 
i
t
 
i
s
 
m
e
a
s
u
r
e
d
 
c
h
e
a
p
e
r
.
 
A
 
f
r
a
m
e
 
t
h
a
t
 
h
a
s
h
e
s
 
i
t
s
 
s
t
a
t
e
/
/
/
 
f
o
r
 
t
h
e
 
r
e
p
l
a
y
 
l
o
g
 
a
l
w
a
y
s
 
g
o
e
s
:
 
i
t
 
c
o
s
t
s
 
f
a
r
 
m
o
r
e
 
t
h
a
n
 
t
h
e
 
f
r
a
m
e
s
 
a
r
o
u
n
d
/
/
/
 
i
t
,
 
w
h
o
s
e
 
c
o
s
t
 
t
h
e
 
e
s
t
i
m
a
t
e
 
f
o
l
l
o
w
s
,
 
a
n
d
 
i
t
s
 
t
i
c
k
 
i
s
 
k
n
o
w
n
 
b
e
f
o
r
e
 
i
t
 
r
u
n
s
.
f
n
 
f
r
a
m
e
_
t
i
c
k
s
_
i
n
l
i
n
e
(
 
 
 
 
m
u
s
t
_
t
i
c
k
_
i
n
l
i
n
e
:
 
b
o
o
l
,
 
 
 
 
a
l
w
a
y
s
_
l
e
n
d
:
 
b
o
o
l
,
 
 
 
 
h
a
s
h
e
s
_
s
t
a
t
e
:
 
b
o
o
l
,
 
 
 
 
a
n
o
t
h
e
r
_
p
a
s
s
_
f
o
l
l
o
w
s
:
 
b
o
o
l
,
 
 
 
 
l
e
n
d
_
c
o
s
t
:
 
O
p
t
i
o
n
<
s
t
d
:
:
t
i
m
e
:
:
D
u
r
a
t
i
o
n
>
,
 
 
 
 
e
x
p
e
c
t
e
d
_
c
o
s
t
:
 
s
t
d
:
:
t
i
m
e
:
:
D
u
r
a
t
i
o
n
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
 
l
e
n
d
i
n
g
_
i
s
_
c
h
e
a
p
e
r
 
=
 
l
e
n
d
_
c
o
s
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
l
e
n
t
|
 
e
x
p
e
c
t
e
d
_
c
o
s
t
 
>
 
l
e
n
t
)
;
 
 
 
 
l
e
t
 
w
o
r
t
h
_
l
e
n
d
i
n
g
 
=
 
a
l
w
a
y
s
_
l
e
n
d
 
|
|
 
h
a
s
h
e
s
_
s
t
a
t
e
 
|
|
 
l
e
n
d
_
c
o
s
t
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
e
n
d
i
n
g
_
i
s
_
c
h
e
a
p
e
r
;
 
 
 
 
m
u
s
t
_
t
i
c
k
_
i
n
l
i
n
e
 
 
 
 
 
 
 
 
|
|
 
!
w
o
r
t
h
_
l
e
n
d
i
n
g
 
 
 
 
 
 
 
 
|
|
 
(
a
n
o
t
h
e
r
_
p
a
s
s
_
f
o
l
l
o
w
s
 
&
&
 
!
(
l
e
n
d
i
n
g
_
i
s
_
c
h
e
a
p
e
r
 
|
|
 
h
a
s
h
e
s
_
s
t
a
t
e
)
)
}
/
/
/
 
H
o
w
 
o
f
t
e
n
 
a
n
 
o
f
f
l
i
n
e
 
m
a
t
c
h
 
h
a
s
h
e
s
 
i
t
s
 
s
t
a
t
e
 
f
o
r
 
t
h
e
 
r
e
p
l
a
y
 
l
o
g
:
 
e
v
e
r
y
/
/
/
 
3
0
0
t
h
 
t
i
c
k
,
 
a
b
o
u
t
 
f
i
v
e
 
s
e
c
o
n
d
s
 
a
t
 
G
a
m
e
S
p
e
e
d
 
1
,
 
a
n
d
 
a
f
t
e
r
 
t
h
e
 
f
r
a
m
e
 
t
h
a
t
/
/
/
 
e
n
d
s
 
t
h
e
 
m
a
t
c
h
.
 
O
n
l
y
 
t
h
e
 
r
e
p
l
a
y
 
l
o
g
'
s
 
d
i
a
g
n
o
s
t
i
c
 
c
h
e
c
k
s
 
r
e
a
d
 
i
t
,
 
a
n
d
/
/
/
 
r
e
p
l
a
y
 
v
e
r
i
f
i
c
a
t
i
o
n
 
c
o
m
p
a
r
e
s
 
o
n
l
y
 
t
h
e
 
t
i
c
k
s
 
t
h
e
 
l
o
g
 
r
e
c
o
r
d
e
d
;
 
o
n
 
a
 
l
a
r
g
e
/
/
/
 
m
a
p
 
w
i
t
h
 
m
a
n
y
 
h
o
u
s
e
s
 
o
n
e
 
h
a
s
h
 
c
o
s
t
s
 
m
o
r
e
 
t
h
a
n
 
a
 
f
r
a
m
e
'
s
 
b
u
d
g
e
t
.
 
N
e
t
w
o
r
k
/
/
/
 
m
a
t
c
h
e
s
 
k
e
e
p
 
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
r
e
p
l
a
y
:
:
P
L
A
Y
_
H
A
S
H
_
I
N
T
E
R
V
A
L
`
]
.
c
o
n
s
t
 
O
F
F
L
I
N
E
_
R
E
P
L
A
Y
_
H
A
S
H
_
I
N
T
E
R
V
A
L
:
 
s
t
d
:
:
n
u
m
:
:
N
o
n
Z
e
r
o
U
6
4
 
=
 
s
t
d
:
:
n
u
m
:
:
N
o
n
Z
e
r
o
U
6
4
:
:
n
e
w
(
3
0
0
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
/
/
/
 
T
h
e
 
r
e
p
l
a
y
-
l
o
g
 
h
a
s
h
 
i
n
t
e
r
v
a
l
 
o
f
 
n
o
r
m
a
l
 
p
l
a
y
:
 
o
f
f
l
i
n
e
 
o
r
 
`
n
e
t
w
o
r
k
`
.
f
n
 
p
l
a
y
_
h
a
s
h
_
i
n
t
e
r
v
a
l
(
n
e
t
w
o
r
k
:
 
b
o
o
l
)
 
-
>
 
s
t
d
:
:
n
u
m
:
:
N
o
n
Z
e
r
o
U
6
4
 
{
 
 
 
 
i
f
 
n
e
t
w
o
r
k
 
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
r
e
p
l
a
y
:
:
P
L
A
Y
_
H
A
S
H
_
I
N
T
E
R
V
A
L
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
O
F
F
L
I
N
E
_
R
E
P
L
A
Y
_
H
A
S
H
_
I
N
T
E
R
V
A
L
 
 
 
 
}
}
/
/
/
 
G
a
m
e
 
s
p
e
e
d
 
a
n
d
 
n
e
t
w
o
r
k
 
F
P
S
 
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
 
f
r
a
m
e
 
t
i
m
e
r
.
/
/
/
 
R
e
l
a
y
-
s
e
q
u
e
n
c
e
d
 
p
l
a
y
 
u
s
e
s
 
t
h
e
 
o
n
l
i
n
e
 
p
a
c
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
 
l
o
c
a
l
_
p
a
c
i
n
g
_
i
n
p
u
t
s
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
)
 
-
>
 
(
u
8
,
 
O
p
t
i
o
n
<
u
1
6
>
)
 
{
 
 
 
 
l
e
t
 
g
a
m
e
_
s
p
e
e
d
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
r
t
|
 
&
r
t
.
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
g
a
m
e
_
o
p
t
i
o
n
s
:
:
c
l
a
m
p
_
g
a
m
e
_
s
p
e
e
d
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
_
g
a
m
e
_
o
p
t
i
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
a
m
e
_
s
p
e
e
d
 
a
s
 
i
3
2
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
|
s
i
m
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
g
a
m
e
_
o
p
t
i
o
n
s
:
:
c
l
a
m
p
_
g
a
m
e
_
s
p
e
e
d
(
s
i
m
.
s
e
s
s
i
o
n
(
)
.
g
a
m
e
_
o
p
t
i
o
n
s
(
)
.
g
a
m
e
_
s
p
e
e
d
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
(
g
a
m
e
_
s
p
e
e
d
,
 
s
u
p
e
r
:
:
n
e
t
w
o
r
k
_
m
a
t
c
h
:
:
f
r
a
m
e
_
b
u
d
g
e
t
(
s
t
a
t
e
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
n
l
i
n
e
 
p
a
c
e
r
'
s
 
i
n
p
u
t
s
 
f
o
r
 
c
a
n
o
n
i
c
a
l
 
`
f
r
a
m
e
`
:
 
t
h
e
 
r
e
l
a
y
'
s
 
t
i
m
i
n
g
 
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
 
`
f
r
a
m
e
`
 
i
s
 
b
e
i
n
g
 
r
e
c
o
v
e
r
e
d
.
 
`
N
o
n
e
`
 
w
h
i
l
e
 
t
h
e
 
m
a
t
c
h
 
i
s
 
h
e
l
d
/
/
/
 
(
p
a
u
s
e
d
,
 
f
o
c
u
s
-
f
r
o
z
e
n
,
 
s
c
e
n
a
r
i
o
-
p
a
u
s
e
d
,
 
r
e
p
l
a
y
i
n
g
 
o
r
 
f
r
a
m
e
-
s
t
e
p
p
i
n
g
)
 
o
r
/
/
/
 
b
e
f
o
r
e
 
t
h
e
 
r
e
l
a
y
'
s
 
t
i
m
i
n
g
 
a
r
r
i
v
e
s
;
 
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
 
f
r
o
n
t
i
e
r
 
a
l
o
n
e
 
t
h
e
n
/
/
/
 
a
d
m
i
t
s
 
f
r
a
m
e
s
 
(
`
L
o
c
a
l
F
r
a
m
e
P
a
c
e
r
:
:
a
d
m
i
t
s
_
c
a
n
o
n
i
c
a
l
_
f
r
a
m
e
`
)
.
 
T
h
e
 
p
a
s
s
,
 
t
h
e
/
/
/
 
l
e
n
d
 
d
e
c
i
s
i
o
n
,
 
t
h
e
 
c
a
t
c
h
-
u
p
 
s
e
r
v
i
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
n
d
e
r
 
c
o
n
t
i
n
u
a
t
i
o
n
 
a
l
l
 
a
s
k
/
/
/
 
t
h
i
s
;
 
e
a
c
h
 
k
e
e
p
s
 
i
t
s
 
o
w
n
 
p
o
l
i
c
y
 
f
o
r
 
a
 
t
e
r
m
i
n
a
l
 
n
e
t
w
o
r
k
 
e
r
r
o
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
 
o
n
l
i
n
e
_
p
a
c
i
n
g
_
i
n
p
u
t
s
(
 
 
 
 
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
 
 
 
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
 
 
 
 
n
o
w
_
m
s
:
 
u
6
4
,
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
c
r
a
t
e
:
:
n
e
t
:
:
l
i
v
e
_
c
o
m
m
a
n
d
s
:
:
S
e
q
u
e
n
c
e
d
T
i
m
i
n
g
,
 
b
o
o
l
)
>
 
{
 
 
 
 
l
e
t
 
l
i
v
e
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
i
v
e
_
n
e
t
w
o
r
k
.
a
s
_
r
e
f
(
)
?
;
 
 
 
 
l
e
t
 
s
e
s
s
i
o
n
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
)
?
 
 
 
 
 
 
 
 
.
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
 
 
 
 
 
 
 
 
.
s
e
s
s
i
o
n
(
)
;
 
 
 
 
i
f
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
p
a
u
s
e
d
(
)
 
 
 
 
 
 
 
 
|
|
 
s
t
a
t
e
.
f
o
c
u
s
_
f
r
e
e
z
e
_
a
c
t
i
v
e
(
)
 
 
 
 
 
 
 
 
|
|
 
s
e
s
s
i
o
n
.
s
c
e
n
a
r
i
o
_
p
a
u
s
e
d
(
)
 
 
 
 
 
 
 
 
|
|
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
i
s
_
r
e
p
l
a
y
_
p
l
a
y
b
a
c
k
(
)
 
 
 
 
 
 
 
 
|
|
 
s
t
a
t
e
.
d
i
a
g
.
d
e
b
u
g
_
f
r
a
m
e
_
s
t
e
p
_
r
e
q
u
e
s
t
e
d
 
 
 
 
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
 
t
i
m
i
n
g
 
=
 
l
i
v
e
.
s
e
q
u
e
n
c
e
d
_
t
i
m
i
n
g
(
)
?
;
 
 
 
 
S
o
m
e
(
(
t
i
m
i
n
g
,
 
l
i
v
e
.
r
e
c
o
v
e
r
y
_
s
t
a
t
u
s
(
n
o
w
_
m
s
 
a
s
 
u
3
2
,
 
f
r
a
m
e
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
)
)
}
/
/
/
 
D
e
b
u
g
 
s
p
e
e
d
 
i
s
 
l
i
m
i
t
e
d
 
t
o
 
a
n
 
o
f
f
l
i
n
e
 
S
k
i
r
m
i
s
h
;
 
o
n
l
i
n
e
,
 
L
A
N
 
a
n
d
 
c
a
m
p
a
i
g
n
/
/
/
 
p
l
a
y
 
k
e
e
p
 
o
n
e
 
f
r
a
m
e
 
p
e
r
 
p
a
c
e
d
 
i
n
t
e
r
v
a
l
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
 
d
e
b
u
g
_
s
p
e
e
d
_
a
l
l
o
w
e
d
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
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
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
_
m
o
d
e
(
)
 
=
=
 
s
u
p
e
r
:
:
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
e
s
s
i
o
n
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
 
 
 
 
 
 
 
 
&
&
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
i
v
e
_
n
e
t
w
o
r
k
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
f
n
 
s
h
o
u
l
d
_
r
e
c
o
r
d
_
r
e
p
l
a
y
_
t
i
c
k
(
t
i
c
k
_
r
e
s
u
l
t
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
T
i
c
k
R
e
s
u
l
t
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
/
/
 
T
h
e
 
f
r
a
m
e
 
t
a
i
l
 
a
l
w
a
y
s
 
e
m
i
t
s
 
a
 
h
a
s
h
 
o
n
 
a
 
c
o
m
p
l
e
t
e
d
 
t
e
r
m
i
n
a
l
 
f
r
a
m
e
,
 
 
 
 
/
/
 
i
n
c
l
u
d
i
n
g
 
C
o
o
p
e
r
a
t
i
v
e
'
s
 
r
e
s
u
l
t
 
w
i
t
h
o
u
t
 
a
 
s
c
o
r
e
 
s
n
a
p
s
h
o
t
.
 
S
u
s
p
e
n
d
e
d
 
 
 
 
/
/
 
p
r
e
f
i
x
e
s
 
l
e
a
v
e
 
b
o
t
h
 
t
h
e
 
f
r
a
m
e
 
c
o
m
m
i
t
 
a
n
d
 
h
a
s
h
 
f
o
r
 
t
h
e
 
r
e
s
u
m
e
d
 
t
a
i
l
.
 
 
 
 
t
i
c
k
_
r
e
s
u
l
t
.
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
|
|
 
t
i
c
k
_
r
e
s
u
l
t
.
s
t
a
t
e
_
h
a
s
h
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
f
n
 
r
e
c
o
r
d
_
r
e
p
l
a
y
_
f
r
a
m
e
(
l
o
g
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
e
p
l
a
y
L
o
g
>
,
 
o
u
t
p
u
t
:
 
&
m
u
t
 
S
i
m
F
r
a
m
e
O
u
t
p
u
t
)
 
{
 
 
 
 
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
l
o
g
)
 
=
 
l
o
g
 
 
 
 
 
 
 
 
&
&
 
s
h
o
u
l
d
_
r
e
c
o
r
d
_
r
e
p
l
a
y
_
t
i
c
k
(
&
o
u
t
p
u
t
.
t
i
c
k
)
 
 
 
 
{
 
 
 
 
 
 
 
 
l
o
g
.
r
e
c
o
r
d
_
t
i
c
k
(
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
p
u
t
.
t
i
c
k
.
t
i
c
k
,
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
p
u
t
.
t
a
k
e
_
a
d
m
i
t
t
e
d
_
c
o
m
m
a
n
d
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
p
u
t
.
t
i
c
k
.
s
t
a
t
e
_
h
a
s
h
,
 
 
 
 
 
 
 
 
)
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
l
e
t
e
 
t
h
e
 
e
x
a
c
t
 
f
r
a
m
e
 
s
u
s
p
e
n
d
e
d
 
b
y
 
E
x
e
c
u
t
e
D
o
L
i
s
t
'
s
 
m
e
s
s
a
g
e
 
b
o
x
.
 
R
e
u
s
e
/
/
/
 
e
v
e
r
y
 
o
u
t
p
u
t
 
c
o
n
s
u
m
e
r
 
b
e
l
o
w
;
 
n
e
i
t
h
e
r
 
i
n
p
u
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
 
n
o
r
 
L
o
g
i
c
 
r
u
n
s
 
a
g
a
i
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
u
m
e
_
a
f
t
e
r
_
n
e
t
w
o
r
k
_
f
a
i
l
u
r
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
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
d
v
a
n
c
e
_
o
n
e
_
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
_
f
r
a
m
e
(
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
,
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
F
r
a
m
e
R
e
s
u
m
e
:
:
C
h
e
c
k
s
u
m
M
o
d
a
l
,
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
)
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
 
l
e
a
v
e
_
n
e
t
w
o
r
k
_
w
a
i
t
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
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
d
v
a
n
c
e
_
o
n
e
_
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
_
f
r
a
m
e
(
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
,
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
F
r
a
m
e
R
e
s
u
m
e
:
:
N
e
t
w
o
r
k
L
e
a
v
e
,
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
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
e
n
u
m
 
F
r
a
m
e
R
e
s
u
m
e
 
{
 
 
 
 
N
o
n
e
,
 
 
 
 
C
h
e
c
k
s
u
m
M
o
d
a
l
,
 
 
 
 
N
e
t
w
o
r
k
W
a
i
t
,
 
 
 
 
N
e
t
w
o
r
k
L
e
a
v
e
,
 
 
 
 
O
u
t
c
o
m
e
W
a
i
t
,
 
 
 
 
/
/
/
 
Q
u
e
u
e
_
A
I
 
o
f
 
a
 
n
e
t
w
o
r
k
 
f
r
a
m
e
 
w
h
o
s
e
 
L
o
g
i
c
 
r
a
n
 
o
n
 
t
h
e
 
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
 
t
h
r
e
a
d
 
 
 
 
/
/
/
 
(
`
D
e
f
e
r
r
e
d
C
l
i
e
n
t
E
f
f
e
c
t
s
:
:
h
a
n
d
s
_
o
f
f
_
q
u
e
u
e
`
)
.
 
I
t
 
r
e
s
u
m
e
s
 
a
s
 
a
 
n
e
t
w
o
r
k
 
 
 
 
/
/
/
 
w
a
i
t
 
d
o
e
s
;
 
t
h
e
 
t
h
r
e
a
d
'
s
 
p
a
r
t
 
a
l
r
e
a
d
y
 
c
o
u
n
t
e
d
 
t
h
e
 
f
r
a
m
e
'
s
 
c
o
s
t
.
 
 
 
 
Q
u
e
u
e
H
a
n
d
o
f
f
,
}
i
m
p
l
 
F
r
a
m
e
R
e
s
u
m
e
 
{
 
 
 
 
/
/
/
 
R
u
n
 
t
h
e
 
f
r
a
m
e
 
t
h
i
s
 
r
e
s
u
m
e
 
n
a
m
e
s
 
w
i
t
h
 
t
h
e
 
c
a
l
l
e
r
'
s
 
e
f
f
e
c
t
s
.
 
 
 
 
f
n
 
r
u
n
(
 
 
 
 
 
 
 
 
s
e
l
f
,
 
 
 
 
 
 
 
 
r
t
:
 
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
r
u
n
t
i
m
e
:
:
S
i
m
R
u
n
t
i
m
e
,
 
 
 
 
 
 
 
 
d
u
e
_
c
o
m
m
a
n
d
s
:
 
&
[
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
m
a
n
d
:
:
C
o
m
m
a
n
d
E
n
v
e
l
o
p
e
]
,
 
 
 
 
 
 
 
 
t
i
c
k
_
l
a
n
e
:
 
T
i
c
k
L
a
n
e
,
 
 
 
 
 
 
 
 
e
f
f
e
c
t
s
:
 
&
m
u
t
 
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
S
i
m
F
r
a
m
e
O
u
t
p
u
t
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
A
d
v
a
n
c
e
E
r
r
o
r
>
 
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
C
h
e
c
k
s
u
m
M
o
d
a
l
 
=
>
 
r
t
.
r
e
s
u
m
e
_
a
f
t
e
r
_
n
e
t
w
o
r
k
_
f
a
i
l
u
r
e
(
e
f
f
e
c
t
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
N
e
t
w
o
r
k
W
a
i
t
 
|
 
S
e
l
f
:
:
Q
u
e
u
e
H
a
n
d
o
f
f
 
=
>
 
r
t
.
r
e
s
u
m
e
_
n
e
t
w
o
r
k
_
w
a
i
t
(
e
f
f
e
c
t
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
N
e
t
w
o
r
k
L
e
a
v
e
 
=
>
 
r
t
.
l
e
a
v
e
_
n
e
t
w
o
r
k
_
w
a
i
t
(
e
f
f
e
c
t
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
O
u
t
c
o
m
e
W
a
i
t
 
=
>
 
r
t
.
r
e
s
u
m
e
_
o
u
t
c
o
m
e
_
w
a
i
t
(
e
f
f
e
c
t
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
N
o
n
e
 
=
>
 
r
t
.
a
d
v
a
n
c
e
_
f
r
a
m
e
(
d
u
e
_
c
o
m
m
a
n
d
s
,
 
S
I
M
_
T
I
C
K
_
M
S
,
 
t
i
c
k
_
l
a
n
e
,
 
e
f
f
e
c
t
s
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
H
o
u
s
e
+
5
6
F
9
,
 
t
h
e
 
H
o
u
s
e
 
c
o
l
o
u
r
 
a
n
 
A
r
e
s
 
`
B
e
a
m
.
I
s
H
o
u
s
e
C
o
l
o
r
`
 
b
i
r
t
h
 
k
e
e
p
s
/
/
/
 
(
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
_
F
i
r
e
R
a
d
B
e
a
m
1
,
 
A
r
e
s
.
d
l
l
 
1
0
0
5
6
0
1
0
)
,
 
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
 
c
o
l
o
u
r
-
m
a
p
 
l
o
o
k
u
p
 
t
h
e
 
o
t
h
e
r
 
H
o
u
s
e
+
5
6
F
9
 
r
e
a
d
e
r
s
 
u
s
e
.
f
n
 
h
o
u
s
e
_
r
g
b
(
 
 
 
 
r
u
n
t
i
m
e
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
r
u
n
t
i
m
e
:
:
S
i
m
R
u
n
t
i
m
e
>
,
 
 
 
 
c
o
l
o
r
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
C
o
l
o
r
M
a
p
,
 
 
 
 
o
w
n
e
r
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
,
)
 
-
>
 
[
u
8
;
 
3
]
 
{
 
 
 
 
l
e
t
 
S
o
m
e
(
r
u
n
t
i
m
e
)
 
=
 
r
u
n
t
i
m
e
 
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
 
[
0
;
 
3
]
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
n
a
m
e
 
=
 
r
u
n
t
i
m
e
.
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
.
r
e
s
o
l
v
e
(
o
w
n
e
r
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
o
l
o
r
s
 
 
 
 
 
 
 
 
.
g
e
t
(
n
a
m
e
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
h
o
u
s
e
_
c
o
l
o
r
s
:
:
N
O
_
R
E
M
A
P
)
;
 
 
 
 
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
p
a
l
e
t
t
e
_
l
i
g
h
t
:
:
h
o
u
s
e
_
c
o
l
o
r
_
r
g
b
(
&
r
u
n
t
i
m
e
.
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
.
h
o
u
s
e
_
c
o
l
o
r
_
r
a
m
p
s
,
 
i
n
d
e
x
)
}
/
/
/
 
H
o
u
s
e
+
5
6
F
C
,
 
t
h
e
 
l
a
s
e
r
 
c
o
l
o
r
 
a
 
`
L
a
s
e
r
C
o
l
o
r
:
:
H
o
u
s
e
`
 
o
r
 
`
B
e
a
m
.
I
s
H
o
u
s
e
C
o
l
o
r
`
/
/
/
 
b
i
r
t
h
 
r
e
s
o
l
v
e
s
 
t
h
r
o
u
g
h
.
f
n
 
h
o
u
s
e
_
l
a
s
e
r
_
r
g
b
(
 
 
 
 
r
u
n
t
i
m
e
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
r
u
n
t
i
m
e
:
:
S
i
m
R
u
n
t
i
m
e
>
,
 
 
 
 
c
o
l
o
r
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
C
o
l
o
r
M
a
p
,
 
 
 
 
o
w
n
e
r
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
,
)
 
-
>
 
[
u
8
;
 
3
]
 
{
 
 
 
 
l
e
t
 
S
o
m
e
(
r
u
n
t
i
m
e
)
 
=
 
r
u
n
t
i
m
e
 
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
 
[
0
;
 
3
]
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
n
a
m
e
 
=
 
r
u
n
t
i
m
e
.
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
.
r
e
s
o
l
v
e
(
o
w
n
e
r
)
;
 
 
 
 
/
/
 
C
r
e
a
t
e
H
o
u
s
e
s
 
g
i
v
e
s
 
t
h
e
 
t
w
o
 
l
i
t
e
r
a
l
 
s
p
e
c
i
a
l
 
h
o
u
s
e
s
 
I
n
i
t
C
o
l
o
r
 
 
 
 
/
/
 
(
0
x
6
8
8
3
2
0
/
0
x
6
8
8
3
7
3
,
 
w
h
i
c
h
 
w
r
i
t
e
s
 
+
5
6
F
9
 
o
n
l
y
)
 
b
u
t
 
n
o
 
C
o
m
p
u
t
e
R
e
m
a
p
,
 
s
o
 
 
 
 
/
/
 
t
h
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
o
r
'
s
 
w
h
i
t
e
 
+
5
6
F
C
.
.
+
5
6
F
E
 
(
0
x
4
F
5
C
2
E
.
.
0
x
4
F
5
C
5
4
)
 
s
t
a
y
s
.
 
 
 
 
i
f
 
!
r
u
n
t
i
m
e
.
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
.
s
e
s
s
i
o
n
(
)
.
u
s
e
s
_
c
a
m
p
a
i
g
n
_
w
o
r
l
d
(
)
 
 
 
 
 
 
 
 
&
&
 
(
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
"
N
e
u
t
r
a
l
"
)
 
|
|
 
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
"
S
p
e
c
i
a
l
"
)
)
 
 
 
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
[
0
x
F
F
;
 
3
]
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
 
c
o
l
o
r
s
.
g
e
t
(
n
a
m
e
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
 
 
 
 
 
 
 
 
c
o
l
o
r
s
 
 
 
 
 
 
 
 
 
 
 
 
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
n
d
(
|
(
c
a
n
d
i
d
a
t
e
,
 
_
)
|
 
c
a
n
d
i
d
a
t
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
n
a
m
e
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
(
_
,
 
&
c
o
l
o
r
)
|
 
c
o
l
o
r
)
 
 
 
 
}
)
;
 
 
 
 
i
n
d
e
x
.
m
a
p
_
o
r
(
[
0
;
 
3
]
,
 
|
i
n
d
e
x
|
 
{
 
 
 
 
 
 
 
 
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
p
a
l
e
t
t
e
_
l
i
g
h
t
:
:
h
o
u
s
e
_
l
a
s
e
r
_
r
g
b
(
 
 
 
 
 
 
 
 
 
 
 
 
&
r
u
n
t
i
m
e
.
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
.
h
o
u
s
e
_
c
o
l
o
r
_
r
a
m
p
s
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
d
e
x
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
)
}
f
n
 
a
d
v
a
n
c
e
_
o
n
e
_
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
_
f
r
a
m
e
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
t
i
c
k
_
l
a
n
e
:
 
T
i
c
k
L
a
n
e
,
 
 
 
 
m
o
u
s
e
_
s
c
r
o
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
f
3
2
,
 
f
3
2
)
>
,
 
 
 
 
r
e
s
u
m
e
:
 
F
r
a
m
e
R
e
s
u
m
e
,
 
 
 
 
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
 
f
r
a
m
e
 
m
u
s
t
 
e
n
d
 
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
a
l
l
:
 
a
n
 
e
x
a
c
t
 
s
t
e
p
 
o
r
 
a
 
d
e
b
u
g
 
 
 
 
/
/
 
f
r
a
m
e
 
s
t
e
p
 
n
e
v
e
r
 
g
o
e
s
 
t
o
 
t
h
e
 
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
 
t
h
r
e
a
d
.
 
 
 
 
i
n
l
i
n
e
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
 
 
 
 
/
/
 
d
o
c
s
/
s
i
m
-
t
h
r
e
a
d
.
m
d
 
p
h
a
s
e
 
4
:
 
t
h
e
 
t
i
c
k
 
t
h
e
 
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
 
t
h
r
e
a
d
 
r
a
n
 
s
i
n
c
e
 
 
 
 
/
/
 
t
h
e
 
l
a
s
t
 
p
a
s
s
 
f
i
n
i
s
h
e
s
 
f
i
r
s
t
,
 
s
o
 
t
h
i
s
 
f
r
a
m
e
 
s
t
a
r
t
s
 
f
r
o
m
 
i
t
s
 
r
e
s
u
l
t
s
.
 
 
 
 
/
/
 
T
h
a
t
 
t
a
i
l
 
t
a
k
e
s
 
t
h
i
s
 
p
a
s
s
'
s
 
c
a
m
e
r
a
 
s
c
r
o
l
l
.
 
 
 
 
l
e
t
 
t
h
r
e
a
d
e
d
_
f
i
n
i
s
h
e
d
 
=
 
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
t
i
c
k
(
s
t
a
t
e
,
 
m
o
u
s
e
_
s
c
r
o
l
l
)
;
 
 
 
 
l
e
t
 
m
o
u
s
e
_
s
c
r
o
l
l
 
=
 
i
f
 
t
h
r
e
a
d
e
d
_
f
i
n
i
s
h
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
 
 
 
 
 
 
 
 
N
o
n
e
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
m
o
u
s
e
_
s
c
r
o
l
l
 
 
 
 
}
;
 
 
 
 
i
f
 
t
h
r
e
a
d
e
d
_
f
i
n
i
s
h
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
 
 
 
 
 
 
 
 
&
&
 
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
A
p
p
:
:
h
o
u
s
e
_
o
u
t
c
o
m
e
_
w
a
i
t
_
p
e
n
d
i
n
g
(
s
t
a
t
e
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
u
p
e
r
:
:
n
e
t
w
o
r
k
_
f
a
i
l
u
r
e
:
:
p
e
n
d
i
n
g
(
s
t
a
t
e
)
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
f
r
a
m
e
_
s
t
o
p
p
e
d
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
p
e
n
d
i
n
g
_
n
e
t
w
o
r
k
_
w
a
i
t
(
s
t
a
t
e
)
)
 
 
 
 
{
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
n
e
x
t
 
p
a
s
s
 
r
e
s
u
m
e
s
 
t
h
a
t
 
f
r
a
m
e
 
i
n
l
i
n
e
.
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
t
h
r
e
a
d
e
d
_
f
i
n
i
s
h
e
d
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
f
a
l
s
e
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
r
e
p
l
a
y
i
n
g
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
i
s
_
r
e
p
l
a
y
_
p
l
a
y
b
a
c
k
(
)
;
 
 
 
 
l
e
t
 
r
e
s
u
m
i
n
g
 
=
 
r
e
s
u
m
e
 
!
=
 
F
r
a
m
e
R
e
s
u
m
e
:
:
N
o
n
e
;
 
 
 
 
/
/
 
M
a
i
n
T
i
c
k
5
5
D
3
D
A
.
.
5
5
D
E
3
A
:
 
a
 
H
o
u
s
e
 
o
u
t
c
o
m
e
 
m
o
d
a
l
 
c
a
n
 
s
u
s
p
e
n
d
 
L
o
g
i
c
 
b
e
f
o
r
e
 
 
 
 
/
/
 
Q
u
e
u
e
_
A
I
.
 
K
e
e
p
 
i
t
s
 
s
t
a
r
t
 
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
 
c
h
a
n
n
e
l
 
u
n
t
i
l
 
t
h
a
t
 
b
o
u
n
d
a
r
y
,
 
t
h
e
n
 
 
 
 
/
/
 
t
a
k
e
 
i
t
 
o
n
c
e
;
 
s
u
b
s
e
q
u
e
n
t
 
n
e
t
w
o
r
k
-
w
a
i
t
 
p
o
l
l
s
 
d
o
 
n
o
t
 
a
d
d
 
s
a
m
p
l
e
s
.
 
 
 
 
i
f
 
!
r
e
s
u
m
i
n
g
 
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
l
i
v
e
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
i
v
e
_
n
e
t
w
o
r
k
.
a
s
_
m
u
t
(
)
 
{
 
 
 
 
 
 
 
 
l
i
v
e
.
b
e
g
i
n
_
p
r
o
c
e
s
s
i
n
g
(
s
u
p
e
r
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
 
a
s
 
u
3
2
)
;
 
 
 
 
}
 
 
 
 
/
/
 
W
i
t
h
 
`
C
u
s
t
o
m
 
E
n
d
 
G
a
m
e
 
M
o
v
i
e
`
 
o
n
,
 
t
h
e
 
r
e
s
u
l
t
'
s
 
o
w
n
 
E
V
A
 
l
i
n
e
 
w
a
i
t
s
 
u
n
t
i
l
 
 
 
 
/
/
 
n
o
 
c
o
m
m
a
n
d
e
r
 
c
l
i
p
 
i
s
 
i
n
 
i
t
s
 
w
a
y
.
 
S
e
e
 
 
 
 
/
/
 
[
`
s
u
p
e
r
:
:
F
r
a
m
e
C
l
i
e
n
t
B
o
u
n
d
a
r
y
:
:
w
i
t
h
_
d
e
f
e
r
r
e
d
_
v
e
r
d
i
c
t
`
]
.
 
 
 
 
l
e
t
 
d
e
f
e
r
_
v
e
r
d
i
c
t
_
t
o
_
c
l
i
p
 
=
 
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
c
o
m
m
a
n
d
e
r
_
f
e
e
d
b
a
c
k
:
:
w
i
t
h
h
o
l
d
s
_
v
e
r
d
i
c
t
_
l
i
n
e
(
s
t
a
t
e
)
;
 
 
 
 
/
/
 
T
r
i
g
g
e
r
 
d
e
f
i
n
i
t
i
o
n
s
 
a
r
e
 
r
u
n
t
i
m
e
-
b
o
u
n
d
 
(
F
0
7
)
,
 
s
o
 
a
 
l
i
v
e
 
r
u
n
t
i
m
e
 
i
s
 
t
h
e
 
 
 
 
/
/
 
o
n
l
y
 
a
c
t
i
v
i
t
y
 
s
o
u
r
c
e
;
 
t
h
e
 
o
l
d
 
t
r
i
g
g
e
r
-
o
n
l
y
 
f
i
x
t
u
r
e
 
m
o
d
e
 
i
s
 
u
n
r
e
p
r
e
s
e
n
t
a
b
l
e
.
 
 
 
 
l
e
t
 
r
u
n
t
i
m
e
_
a
c
t
i
v
e
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
i
s
_
i
n
s
t
a
l
l
e
d
(
)
;
 
 
 
 
i
f
 
!
r
u
n
t
i
m
e
_
a
c
t
i
v
e
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
t
h
r
e
a
d
e
d
_
f
i
n
i
s
h
e
d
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
f
a
l
s
e
)
;
 
 
 
 
}
 
 
 
 
/
/
 
I
n
p
u
t
 
Q
u
e
u
e
V
o
i
c
e
 
r
e
q
u
e
s
t
s
 
p
r
e
c
e
d
e
 
t
h
i
s
 
L
o
g
i
c
 
p
a
s
s
.
 
T
h
i
s
 
s
h
a
r
e
d
 
c
o
n
s
u
m
e
r
 
 
 
 
/
/
 
o
n
l
y
 
a
d
m
i
t
s
 
q
u
e
u
e
d
 
r
e
q
u
e
s
t
s
;
 
p
o
s
i
t
i
o
n
a
l
 
r
e
d
r
i
v
e
/
E
V
A
 
s
e
r
v
i
c
e
 
r
e
m
a
i
n
 
a
t
 
 
 
 
/
/
 
t
h
e
i
r
 
e
x
i
s
t
i
n
g
 
o
w
n
e
r
s
,
 
a
n
d
 
v
o
i
c
e
s
 
w
a
i
t
 
f
o
r
 
a
c
t
u
a
l
 
T
e
c
h
n
o
-
h
e
a
d
 
m
a
r
k
e
r
s
.
 
 
 
 
i
f
 
!
r
e
s
u
m
i
n
g
 
{
 
 
 
 
 
 
 
 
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
i
m
:
:
d
r
a
i
n
_
p
e
n
d
i
n
g
_
s
o
u
n
d
_
e
v
e
n
t
s
(
s
t
a
t
e
)
;
 
 
 
 
}
 
 
 
 
p
r
e
p
a
r
e
_
r
e
p
l
a
y
_
r
e
c
o
r
d
i
n
g
(
s
t
a
t
e
)
;
 
 
 
 
l
e
t
 
u
n
i
t
_
v
o
i
c
e
_
o
w
n
e
r
s
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
a
u
d
i
o
 
 
 
 
 
 
 
 
.
s
f
x
_
p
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
m
a
p
(
|
s
f
x
|
 
s
f
x
.
p
e
n
d
i
n
g
_
u
n
i
t
_
v
o
i
c
e
_
o
w
n
e
r
s
(
)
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
 
 
 
 
/
/
 
C
o
m
p
u
t
e
 
l
o
c
a
l
 
o
w
n
e
r
 
b
e
f
o
r
e
 
m
u
t
a
b
l
e
 
b
o
r
r
o
w
 
o
f
 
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
.
 
 
 
 
l
e
t
 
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
_
f
o
r
_
f
o
g
 
=
 
p
r
e
f
e
r
r
e
d
_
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
_
n
a
m
e
(
s
t
a
t
e
)
;
 
 
 
 
/
/
 
C
a
c
h
e
 
l
o
c
a
l
 
o
w
n
e
r
 
n
a
m
e
 
b
e
f
o
r
e
 
m
u
t
a
b
l
e
 
s
i
m
 
b
o
r
r
o
w
 
(
a
v
o
i
d
s
 
b
o
r
r
o
w
 
c
o
n
f
l
i
c
t
)
.
 
 
 
 
l
e
t
 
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
_
n
a
m
e
 
=
 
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
i
n
p
u
t
:
:
c
o
m
m
a
n
d
s
:
:
p
r
e
f
e
r
r
e
d
_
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
_
n
a
m
e
(
s
t
a
t
e
)
;
 
 
 
 
l
e
t
 
s
o
u
n
d
_
l
i
s
t
e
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
i
m
:
:
s
o
u
n
d
_
l
i
s
t
e
n
e
r
(
s
t
a
t
e
)
;
 
 
 
 
l
e
t
 
s
e
s
s
i
o
n
_
m
o
d
e
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
_
m
o
d
e
(
)
;
 
 
 
 
l
e
t
 
o
t
h
e
r
_
l
o
c
a
l
_
p
a
u
s
e
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
o
c
a
l
_
p
a
u
s
e
d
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
_
o
w
n
e
r
 
=
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
n
a
t
i
v
e
_
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
i
n
i
t
i
a
l
_
s
a
v
e
 
=
 
i
f
 
!
r
e
s
u
m
i
n
g
 
&
&
 
t
i
c
k
_
l
a
n
e
 
=
=
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
 
{
 
 
 
 
 
 
 
 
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
e
r
s
i
s
t
e
n
c
e
:
:
c
o
m
m
a
n
d
s
:
:
p
r
e
p
a
r
e
_
i
n
i
t
i
a
l
_
c
a
m
p
a
i
g
n
_
s
a
v
e
(
s
t
a
t
e
,
 
r
u
l
e
s
_
o
w
n
e
r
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
 
a
c
c
e
s
s
i
b
i
l
i
t
y
 
r
o
w
s
.
 
T
h
e
 
f
r
a
m
e
'
s
 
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
l
y
 
d
e
l
i
v
e
r
e
d
 
 
 
 
/
/
 
s
o
u
n
d
 
p
r
e
f
i
x
 
i
s
 
p
l
a
y
e
d
 
b
y
 
F
r
a
m
e
C
l
i
e
n
t
B
o
u
n
d
a
r
y
,
 
w
h
o
s
e
 
p
a
s
s
 
a
l
s
o
 
f
i
l
l
s
 
 
 
 
/
/
 
t
h
i
s
 
s
i
n
k
;
 
t
h
e
 
f
r
a
m
e
 
t
a
i
l
 
h
a
n
d
l
e
s
 
t
h
e
 
s
u
f
f
i
x
.
 
B
o
t
h
 
m
u
s
t
 
b
e
 
m
e
r
g
e
d
 
s
o
 
 
 
 
/
/
 
a
n
 
E
V
A
 
r
o
w
 
i
s
 
n
e
v
e
r
 
l
o
s
t
 
j
u
s
t
 
b
e
c
a
u
s
e
 
i
t
s
 
v
o
i
c
e
 
p
l
a
y
e
d
 
e
a
r
l
y
.
 
 
 
 
l
e
t
 
d
e
t
a
i
l
e
d
_
e
v
a
_
t
e
x
t
 
=
 
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
.
o
p
t
i
o
n
s
_
p
r
o
f
i
l
e
.
d
e
t
a
i
l
e
d
_
e
v
a
_
t
e
x
t
;
 
 
 
 
l
e
t
 
p
r
e
f
i
x
_
e
v
a
_
t
e
x
t
 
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
 
f
p
s
_
p
a
n
e
l
_
s
h
o
w
n
 
=
 
s
t
a
t
e
.
r
e
n
d
e
r
e
r
.
p
e
r
f
o
r
m
a
n
c
e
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
v
i
s
i
b
l
e
(
)
;
 
 
 
 
l
e
t
 
o
b
s
e
r
v
i
n
g
_
c
o
m
m
a
n
d
s
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
o
b
s
e
r
v
e
s
_
c
o
m
m
a
n
d
s
(
)
;
 
 
 
 
/
/
 
d
o
c
s
/
s
i
m
-
t
h
r
e
a
d
.
m
d
:
 
a
 
n
e
t
w
o
r
k
 
f
r
a
m
e
 
l
e
n
t
 
t
o
 
t
h
e
 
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
 
t
h
r
e
a
d
 
r
u
n
s
 
 
 
 
/
/
 
t
h
e
r
e
 
u
p
 
t
o
 
Q
u
e
u
e
_
A
I
.
 
A
 
r
e
s
t
o
r
e
 
r
e
p
l
a
y
s
 
m
a
n
y
 
f
r
a
m
e
s
 
p
e
r
 
p
a
s
s
,
 
e
a
c
h
 
 
 
 
/
/
 
w
a
i
t
i
n
g
 
f
o
r
 
t
h
e
 
l
a
s
t
,
 
s
o
 
i
t
 
s
t
a
y
s
 
i
n
l
i
n
e
.
 
 
 
 
l
e
t
 
q
u
e
u
e
_
h
a
n
d
o
f
f
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
t
h
r
e
a
d
_
e
n
a
b
l
e
d
(
)
 
 
 
 
 
 
 
 
&
&
 
!
i
n
l
i
n
e
 
 
 
 
 
 
 
 
&
&
 
r
e
s
u
m
e
 
=
=
 
F
r
a
m
e
R
e
s
u
m
e
:
:
N
o
n
e
 
 
 
 
 
 
 
 
&
&
 
t
i
c
k
_
l
a
n
e
 
=
=
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
 
 
 
 
 
 
 
 
&
&
 
!
r
e
p
l
a
y
i
n
g
 
 
 
 
 
 
 
 
&
&
 
!
o
b
s
e
r
v
i
n
g
_
c
o
m
m
a
n
d
s
 
 
 
 
 
 
 
 
&
&
 
i
n
i
t
i
a
l
_
s
a
v
e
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
 
 
 
 
 
 
 
 
&
&
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
l
i
v
e
_
n
e
t
w
o
r
k
 
 
 
 
 
 
 
 
 
 
 
 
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
i
v
e
|
 
!
l
i
v
e
.
r
e
s
t
o
r
i
n
g
_
m
a
t
c
h
(
)
)
;
 
 
 
 
/
/
 
d
o
c
s
/
s
i
m
-
t
h
r
e
a
d
.
m
d
:
 
a
 
f
r
a
m
e
 
t
h
a
t
 
c
a
n
 
r
u
n
 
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
 
l
e
n
t
 
c
l
i
e
n
t
 
 
 
 
/
/
 
o
w
n
e
r
s
 
t
a
k
e
s
 
w
h
a
t
 
i
t
 
r
e
a
d
s
 
f
r
o
m
 
t
h
e
m
 
n
o
w
 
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
 
i
t
s
 
w
r
i
t
e
s
.
 
 
 
 
l
e
t
 
d
e
f
e
r
r
e
d
 
=
 
(
q
u
e
u
e
_
h
a
n
d
o
f
f
 
 
 
 
 
 
 
 
|
|
 
s
u
p
e
r
:
:
d
e
f
e
r
r
e
d
_
e
f
f
e
c
t
s
:
:
D
e
f
e
r
r
e
d
C
l
i
e
n
t
E
f
f
e
c
t
s
:
:
a
p
p
l
i
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
p
l
a
y
i
n
g
,
 
 
 
 
 
 
 
 
 
 
 
 
o
b
s
e
r
v
i
n
g
_
c
o
m
m
a
n
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
i
t
i
a
l
_
s
a
v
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
,
 
 
 
 
 
 
 
 
)
)
 
 
 
 
.
t
h
e
n
(
|
|
 
{
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
d
e
f
e
r
r
e
d
_
e
f
f
e
c
t
s
:
:
D
e
f
e
r
r
e
d
C
l
i
e
n
t
E
f
f
e
c
t
s
:
:
t
a
k
e
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
p
l
a
n
n
i
n
g
.
a
c
t
i
v
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
a
u
d
i
o
.
s
f
x
_
p
l
a
y
e
r
.
a
s
_
m
u
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
c
e
n
a
r
i
o
_
o
u
t
c
o
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
d
e
f
e
r
_
v
e
r
d
i
c
t
_
t
o
_
c
l
i
p
,
 
 
 
 
 
 
 
 
 
 
 
 
q
u
e
u
e
_
h
a
n
d
o
f
f
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
)
;
 
 
 
 
/
/
 
A
n
 
o
r
d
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
 
r
u
n
s
 
o
n
 
t
h
e
 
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
 
t
h
r
e
a
d
;
 
d
r
a
w
i
n
g
 
r
e
a
d
s
 
i
t
s
 
l
a
s
t
 
 
 
 
/
/
 
p
u
b
l
i
s
h
e
d
 
f
r
a
m
e
.
 
 
 
 
l
e
t
 
t
h
r
e
a
d
e
d
 
=
 
d
e
f
e
r
r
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
 
 
 
 
 
 
 
 
&
&
 
!
i
n
l
i
n
e
 
 
 
 
 
 
 
 
&
&
 
r
e
s
u
m
e
 
=
=
 
F
r
a
m
e
R
e
s
u
m
e
:
:
N
o
n
e
 
 
 
 
 
 
 
 
&
&
 
t
i
c
k
_
l
a
n
e
 
=
=
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
 
 
 
 
 
 
 
 
&
&
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
t
h
r
e
a
d
_
e
n
a
b
l
e
d
(
)
;
 
 
 
 
i
f
 
t
h
r
e
a
d
e
d
 
{
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
f
r
a
m
e
 
p
u
b
l
i
s
h
e
d
 
f
o
r
 
t
h
i
s
 
t
i
c
k
 
s
h
o
w
s
 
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
i
c
k
e
d
 
s
o
 
f
a
r
;
 
 
 
 
 
 
 
 
/
/
 
t
h
e
i
r
 
r
a
d
a
r
-
t
e
r
r
a
i
n
 
m
a
r
k
s
 
g
o
 
t
o
 
t
h
e
 
m
i
n
i
m
a
p
 
w
i
t
h
 
i
t
,
 
s
i
n
c
e
 
n
o
 
d
r
a
w
 
 
 
 
 
 
 
 
/
/
 
t
a
k
e
s
 
t
h
e
m
 
w
h
i
l
e
 
t
h
e
 
t
i
c
k
 
i
s
 
o
u
t
 
(
`
A
p
p
:
:
d
r
a
i
n
_
r
a
d
a
r
_
t
e
r
r
a
i
n
_
m
a
r
k
s
`
)
.
 
 
 
 
 
 
 
 
d
r
a
i
n
_
r
a
d
a
r
_
t
e
r
r
a
i
n
_
m
a
r
k
s
(
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
h
a
s
h
_
i
n
t
e
r
v
a
l
 
=
 
p
l
a
y
_
h
a
s
h
_
i
n
t
e
r
v
a
l
(
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
i
v
e
_
n
e
t
w
o
r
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
)
;
 
 
 
 
l
e
t
 
s
l
o
w
_
t
i
c
k
 
=
 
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
c
n
c
n
e
t
:
:
S
p
a
w
n
S
l
o
w
P
c
:
:
o
f
(
s
t
a
t
e
)
.
t
i
c
k
;
 
 
 
 
/
/
 
A
 
l
e
n
t
 
t
i
c
k
 
p
u
b
l
i
s
h
e
s
 
t
h
e
 
f
r
a
m
e
 
t
h
e
 
l
a
s
t
 
r
e
a
d
 
c
a
p
t
u
r
e
d
:
 
u
n
t
i
l
 
`
l
e
n
d
`
 
 
 
 
/
/
 
b
e
l
o
w
,
 
t
h
i
s
 
d
i
s
p
a
t
c
h
 
w
r
i
t
e
s
 
n
o
t
h
i
n
g
 
a
 
f
r
a
m
e
 
r
e
c
o
r
d
s
.
 
 
 
 
l
e
t
 
p
a
r
t
s
 
=
 
i
f
 
t
h
r
e
a
d
e
d
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
l
e
n
d
_
p
a
r
t
s
(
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
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
t
i
c
k
_
p
a
r
t
s
(
)
 
 
 
 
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
(
r
t
,
 
f
r
a
m
e
_
c
h
e
c
k
s
u
m
s
)
)
 
=
 
p
a
r
t
s
 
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
 
t
h
r
e
a
d
e
d
_
f
i
n
i
s
h
e
d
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
f
a
l
s
e
)
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
s
i
m
 
=
 
&
m
u
t
 
r
t
.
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
;
 
 
 
 
l
e
t
 
n
a
t
i
v
e
_
f
r
a
m
e
 
=
 
s
i
m
.
s
e
s
s
i
o
n
(
)
.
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
(
)
;
 
 
 
 
i
f
 
!
r
e
s
u
m
i
n
g
 
{
 
 
 
 
 
 
 
 
s
i
m
.
p
r
e
p
a
r
e
_
u
n
i
t
_
v
o
i
c
e
_
v
i
s
i
t
s
(
u
n
i
t
_
v
o
i
c
e
_
o
w
n
e
r
s
)
;
 
 
 
 
}
 
 
 
 
/
/
 
N
o
r
m
a
l
 
p
l
a
y
 
h
a
s
h
e
s
 
i
t
s
 
s
t
a
t
e
 
o
n
c
e
 
e
v
e
r
y
 
`
p
l
a
y
_
h
a
s
h
_
i
n
t
e
r
v
a
l
`
 
f
r
a
m
e
s
 
 
 
 
/
/
 
a
n
d
 
o
n
 
t
h
e
 
f
r
a
m
e
 
t
h
a
t
 
e
n
d
s
 
t
h
e
 
m
a
t
c
h
,
 
f
o
r
 
t
h
e
 
r
e
p
l
a
y
 
l
o
g
.
 
 
 
 
s
i
m
.
h
a
s
h
_
s
t
a
t
e
_
e
v
e
r
y
(
i
f
 
r
e
p
l
a
y
i
n
g
 
{
 
 
 
 
 
 
 
 
s
t
d
:
:
n
u
m
:
:
N
o
n
Z
e
r
o
U
6
4
:
:
M
I
N
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
h
a
s
h
_
i
n
t
e
r
v
a
l
 
 
 
 
}
)
;
 
 
 
 
/
/
 
R
e
p
o
r
t
 
p
o
i
n
t
s
 
n
e
e
d
 
t
h
e
 
l
e
d
g
e
r
 
w
h
e
t
h
e
r
 
o
r
 
n
o
t
 
a
 
d
a
s
h
b
o
a
r
d
 
i
s
 
 
 
 
/
/
 
a
t
t
a
c
h
e
d
;
 
`
p
u
b
l
i
s
h
_
i
f
_
d
u
e
`
 
o
n
l
y
 
r
u
n
s
 
w
i
t
h
 
a
 
c
l
i
e
n
t
.
 
E
l
s
e
w
h
e
r
e
 
 
 
 
/
/
 
t
h
e
 
p
e
r
f
o
r
m
a
n
c
e
 
p
a
n
e
l
'
s
 
M
o
s
t
 
C
P
U
 
r
o
w
 
r
e
a
d
s
 
i
t
 
w
h
i
l
e
 
t
h
e
 
p
a
n
e
l
 
s
h
o
w
s
.
 
 
 
 
s
i
m
.
s
e
t
_
f
r
a
m
e
_
p
r
o
f
i
l
i
n
g
(
 
 
 
 
 
 
 
 
c
f
g
!
(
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
l
e
m
e
t
r
y
-
d
a
s
h
b
o
a
r
d
"
)
 
|
|
 
c
f
g
!
(
f
e
a
t
u
r
e
 
=
 
"
p
e
r
f
"
)
 
|
|
 
f
p
s
_
p
a
n
e
l
_
s
h
o
w
n
,
 
 
 
 
)
;
 
 
 
 
/
/
 
D
e
l
a
y
-
z
e
r
o
 
A
n
i
m
C
l
a
s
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
i
o
n
 
c
a
n
 
e
m
i
t
 
S
t
a
r
t
S
o
u
n
d
 
d
u
r
i
n
g
 
t
h
e
 
 
 
 
/
/
 
f
i
n
a
l
 
m
a
p
-
l
o
a
d
 
s
w
e
e
p
.
 
K
e
e
p
 
i
t
 
u
n
t
i
l
 
t
h
i
s
 
f
i
r
s
t
 
t
a
c
t
i
c
a
l
 
d
r
a
i
n
;
 
 
 
 
/
/
 
`
d
r
a
i
n
(
.
.
)
`
 
b
e
l
o
w
 
s
t
i
l
l
 
c
o
n
s
u
m
e
s
 
e
v
e
r
y
 
e
v
e
n
t
 
e
x
a
c
t
l
y
 
o
n
c
e
.
 
 
 
 
/
/
 
A
 
l
e
n
t
 
f
r
a
m
e
 
t
a
k
e
s
 
i
t
s
 
d
u
e
 
c
o
m
m
a
n
d
s
 
o
n
 
t
h
e
 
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
 
t
h
r
e
a
d
,
 
a
f
t
e
r
 
 
 
 
/
/
 
i
t
s
 
f
r
a
m
e
 
i
s
 
p
u
b
l
i
s
h
e
d
:
 
t
a
k
e
n
 
h
e
r
e
,
 
t
h
e
 
p
u
b
l
i
s
h
e
d
 
w
o
r
l
d
 
w
o
u
l
d
 
h
a
v
e
 
a
 
 
 
 
/
/
 
s
e
l
e
c
t
i
o
n
 
o
r
 
c
o
n
t
r
o
l
 
g
r
o
u
p
 
n
e
i
t
h
e
r
 
q
u
e
u
e
d
 
n
o
r
 
a
p
p
l
i
e
d
.
 
 
 
 
l
e
t
 
d
u
e
_
c
o
m
m
a
n
d
s
 
=
 
i
f
 
!
t
h
r
e
a
d
e
d
 
&
&
 
!
r
e
p
l
a
y
i
n
g
 
&
&
 
!
r
e
s
u
m
i
n
g
 
&
&
 
t
i
c
k
_
l
a
n
e
 
=
=
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
 
{
 
 
 
 
 
 
 
 
s
i
m
.
t
a
k
e
_
d
u
e
_
c
o
m
m
a
n
d
s
(
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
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
 
 
 
 
}
;
 
 
 
 
/
/
 
R
e
c
o
r
d
e
d
 
w
h
e
t
h
e
r
 
o
r
 
n
o
t
 
a
 
c
l
i
e
n
t
 
i
s
 
a
t
t
a
c
h
e
d
:
 
t
h
e
 
h
i
s
t
o
r
y
 
r
i
n
g
 
 
 
 
/
/
 
b
a
c
k
f
i
l
l
s
 
a
 
d
a
s
h
b
o
a
r
d
 
t
h
a
t
 
c
o
n
n
e
c
t
s
 
m
i
d
-
m
a
t
c
h
.
 
 
 
 
l
e
t
 
a
d
v
a
n
c
e
_
s
t
a
r
t
e
d
 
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
t
i
m
e
:
:
I
n
s
t
a
n
t
:
:
n
o
w
(
)
;
 
 
 
 
/
/
 
A
 
l
e
n
t
 
t
i
c
k
 
s
p
e
n
d
s
 
i
t
 
o
n
 
t
h
e
 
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
 
t
h
r
e
a
d
,
 
i
n
s
i
d
e
 
i
t
s
 
o
w
n
 
c
o
s
t
.
 
 
 
 
i
f
 
!
t
h
r
e
a
d
e
d
 
{
 
 
 
 
 
 
 
 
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
c
n
c
n
e
t
:
:
S
p
a
w
n
S
l
o
w
P
c
:
:
s
p
e
n
d
(
s
l
o
w
_
t
i
c
k
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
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
_
v
i
s
i
t
s
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
.
s
i
d
e
b
a
r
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
 
 
 
 
 
 
 
 
.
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
_
f
a
c
t
o
r
y
_
v
i
s
i
t
s
(
&
r
t
.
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
)
;
 
 
 
 
l
e
t
 
m
u
t
 
f
i
n
i
s
h
 
=
 
F
r
a
m
e
F
i
n
i
s
h
 
{
 
 
 
 
 
 
 
 
n
a
t
i
v
e
_
f
r
a
m
e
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
_
f
o
r
_
f
o
g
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
_
n
a
m
e
,
 
 
 
 
 
 
 
 
d
e
f
e
r
_
v
e
r
d
i
c
t
_
t
o
_
c
l
i
p
,
 
 
 
 
 
 
 
 
d
e
t
a
i
l
e
d
_
e
v
a
_
t
e
x
t
,
 
 
 
 
 
 
 
 
p
r
e
f
i
x
_
e
v
a
_
t
e
x
t
,
 
 
 
 
 
 
 
 
d
e
f
e
r
r
e
d
,
 
 
 
 
}
;
 
 
 
 
i
f
 
t
h
r
e
a
d
e
d
 
{
 
 
 
 
 
 
 
 
l
e
t
 
j
o
b
 
=
 
m
o
v
e
 
|
r
t
:
 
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
r
u
n
t
i
m
e
:
:
S
i
m
R
u
n
t
i
m
e
|
 
-
>
 
s
u
p
e
r
:
:
s
i
m
_
h
o
s
t
:
:
S
i
m
J
o
b
R
e
s
u
l
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
t
a
r
t
e
d
 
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
t
i
m
e
:
:
I
n
s
t
a
n
t
:
:
n
o
w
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
a
p
p
:
:
c
n
c
n
e
t
:
:
S
p
a
w
n
S
l
o
w
P
c
:
:
s
p
e
n
d
(
s
l
o
w
_
t
i
c
k
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
l
o
g
i
c
_
s
t
a
r
t
e
d
_
m
s
 
=
 
s
u
p
e
r
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
e
f
e
r
r
e
d
 
=
 
f
i
n
i
s
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
d
e
f
e
r
r
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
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
a
 
t
h
r
e
a
d
e
d
 
t
i
c
k
 
d
e
f
e
r
s
 
i
t
s
 
c
l
i
e
n
t
 
e
f
f
e
c
t
s
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
u
e
_
c
o
m
m
a
n
d
s
 
=
 
r
t
.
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
.
t
a
k
e
_
d
u
e
_
c
o
m
m
a
n
d
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
o
u
t
p
u
t
 
=
 
r
u
n
_
d
e
f
e
r
r
e
d
_
t
i
c
k
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
f
e
r
r
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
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
_
v
i
s
i
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
d
u
e
_
c
o
m
m
a
n
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
l
a
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
F
r
a
m
e
R
e
s
u
m
e
:
:
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
B
o
x
:
:
n
e
w
(
T
h
r
e
a
d
e
d
T
i
c
k
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
i
n
i
s
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
p
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
c
o
s
t
:
 
s
t
a
r
t
e
d
.
e
l
a
p
s
e
d
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
i
c
_
m
s
:
 
(
l
o
g
i
c
_
s
t
a
r
t
e
d
_
m
s
,
 
s
u
p
e
r
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
p
a
s
s
e
s
 
a
n
d
 
d
r
a
w
s
 
b
e
s
i
d
e
 
t
h
e
 
t
i
c
k
 
s
h
o
w
 
t
h
e
 
p
l
a
c
e
m
e
n
t
 
p
r
e
v
i
e
w
 
a
n
d
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
c
u
r
s
o
r
'
s
 
k
e
p
t
 
a
n
s
w
e
r
s
,
 
w
h
i
c
h
 
a
s
k
 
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
.
 
A
n
s
w
e
r
e
d
 
n
o
w
,
 
 
 
 
 
 
 
 
/
/
 
w
i
t
h
 
t
h
e
 
w
o
r
l
d
 
h
o
m
e
,
 
t
h
e
y
 
a
r
e
 
o
n
e
 
t
i
c
k
 
l
a
t
e
 
a
t
 
m
o
s
t
 
h
o
w
e
v
e
r
 
m
a
n
y
 
 
 
 
 
 
 
 
/
/
 
t
i
c
k
s
 
i
n
 
a
 
r
o
w
 
a
r
e
 
l
e
n
t
;
 
n
o
 
d
r
a
w
 
m
a
y
 
f
i
n
d
 
t
h
e
 
w
o
r
l
d
 
h
o
m
e
 
b
e
t
w
e
e
n
.
 
 
 
 
 
 
 
 
u
p
d
a
t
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
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
(
s
t
a
t
e
,
 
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
C
e
n
t
r
e
:
:
T
a
c
t
i
c
a
l
)
;
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
u
r
s
o
r
:
:
a
n
s
w
e
r
_
k
e
p
t
_
q
u
e
s
t
i
o
n
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
l
e
n
d
(
B
o
x
:
:
n
e
w
(
j
o
b
)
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
r
e
q
u
e
s
t
)
 
=
 
m
o
u
s
e
_
s
c
r
o
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
c
o
m
m
i
t
_
c
a
m
e
r
a
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
r
e
q
u
e
s
t
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
t
h
r
e
a
d
e
d
_
f
i
n
i
s
h
e
d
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
f
a
l
s
e
)
;
 
 
 
 
}
 
 
 
 
/
/
 
F
0
7
:
 
t
h
e
 
r
u
n
t
i
m
e
 
i
s
 
t
h
e
 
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
 
f
r
a
m
e
 
A
P
I
 
—
 
b
o
u
n
d
 
 
 
 
/
/
 
r
e
s
o
u
r
c
e
s
,
 
n
o
 
c
a
l
l
e
r
-
s
u
b
s
t
i
t
u
t
a
b
l
e
 
i
n
p
u
t
s
.
 
 
 
 
l
e
t
 
m
u
t
 
o
u
t
p
u
t
 
=
 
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
d
e
f
e
r
r
e
d
)
 
=
 
&
m
u
t
 
f
i
n
i
s
h
.
d
e
f
e
r
r
e
d
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
r
u
n
_
d
e
f
e
r
r
e
d
_
t
i
c
k
(
 
 
 
 
 
 
 
 
 
 
 
 
r
t
,
 
 
 
 
 
 
 
 
 
 
 
 
d
e
f
e
r
r
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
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
_
v
i
s
i
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
d
u
e
_
c
o
m
m
a
n
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
l
a
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
u
m
e
,
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
o
u
t
p
u
t
)
 
=
>
 
o
u
t
p
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
e
r
r
o
r
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
o
p
_
f
a
i
l
e
d
_
f
r
a
m
e
(
s
t
a
t
e
,
 
f
a
l
s
e
,
 
&
e
r
r
o
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
t
h
r
e
a
d
e
d
_
f
i
n
i
s
h
e
d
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
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
r
e
p
l
a
y
_
p
l
a
y
b
a
c
k
,
 
o
b
s
e
r
v
a
t
i
o
n
s
)
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
 
 
 
 
 
 
 
 
 
 
 
 
.
p
l
a
y
b
a
c
k
_
a
n
d
_
o
b
s
e
r
v
a
t
i
o
n
s
_
m
u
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
 
o
b
s
e
r
v
a
t
i
o
n
s
 
=
 
o
b
s
e
r
v
a
t
i
o
n
s
;
 
 
 
 
 
 
 
 
l
e
t
 
o
b
s
e
r
v
i
n
g
_
c
o
m
m
a
n
d
s
 
=
 
o
b
s
e
r
v
a
t
i
o
n
s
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
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
o
m
m
a
n
d
_
a
p
p
l
i
e
d
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
c
o
r
d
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
c
o
m
m
a
n
d
:
:
C
o
m
m
a
n
d
R
e
c
o
r
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
p
p
l
i
e
d
:
 
b
o
o
l
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
l
o
g
)
 
=
 
o
b
s
e
r
v
a
t
i
o
n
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
.
r
e
c
o
r
d
(
s
i
m
,
 
r
e
c
o
r
d
,
 
a
p
p
l
i
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
a
c
t
i
v
e
_
t
a
b
 
=
 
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
e
r
s
i
s
t
e
n
c
e
:
:
c
o
m
m
a
n
d
s
:
:
s
a
v
e
d
_
a
c
t
i
v
e
_
t
a
b
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
a
c
t
i
v
e
_
s
i
d
e
b
a
r
_
t
a
b
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
#
[
c
f
g
(
f
e
a
t
u
r
e
 
=
 
"
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
l
e
t
 
s
w
_
s
i
d
e
b
a
r
_
e
x
p
a
n
d
e
d
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
s
w
_
s
i
d
e
b
a
r
.
e
x
p
a
n
d
e
d
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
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
 
i
n
i
t
i
a
l
_
s
a
v
e
;
 
 
 
 
 
 
 
 
l
e
t
 
p
e
r
s
i
s
t
e
n
c
e
 
=
 
&
m
u
t
 
s
t
a
t
e
.
p
e
r
s
i
s
t
e
n
c
e
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
a
m
p
a
i
g
n
_
s
a
v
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
b
a
r
:
 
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
a
p
p
:
:
s
i
d
e
b
a
r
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
:
:
S
i
d
e
b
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
S
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
l
a
p
s
e
d
_
c
l
o
c
k
:
 
&
m
u
t
 
s
u
p
e
r
:
:
f
r
a
m
e
_
p
a
c
e
r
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
E
l
a
p
s
e
d
C
l
o
c
k
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
O
k
(
p
r
e
p
a
r
e
d
)
)
 
=
 
p
r
e
p
a
r
e
d
.
a
s
_
m
u
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
S
t
r
i
p
6
A
8
F
4
2
 
c
l
e
a
r
s
 
r
e
q
u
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
 
M
a
i
n
T
i
c
k
5
5
D
B
C
D
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
P
r
e
p
a
r
a
t
i
o
n
 
p
r
e
c
e
d
e
d
 
t
h
e
 
i
n
p
u
t
 
p
r
e
f
i
x
;
 
s
n
a
p
s
h
o
t
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
s
a
m
e
 
s
i
d
e
b
a
r
 
o
w
n
e
r
 
a
g
a
i
n
 
a
t
 
t
h
e
 
a
c
t
u
a
l
 
s
a
v
e
 
b
o
u
n
d
a
r
y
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
o
w
n
e
r
)
 
=
 
s
i
m
.
s
e
s
s
i
o
n
(
)
.
c
u
r
r
e
n
t
_
h
o
u
s
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
d
e
b
a
r
.
r
e
c
o
n
c
i
l
e
_
f
a
c
t
o
r
y
_
l
i
n
k
s
(
s
i
m
,
 
o
w
n
e
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
o
r
d
e
r
 
=
 
s
i
d
e
b
a
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
a
v
e
d
_
o
r
d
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
o
r
d
e
r
|
 
o
r
d
e
r
.
w
i
t
h
_
a
c
t
i
v
e
_
t
a
b
(
a
c
t
i
v
e
_
t
a
b
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
#
[
c
f
g
(
f
e
a
t
u
r
e
 
=
 
"
p
h
o
b
o
s
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
o
r
d
e
r
 
=
 
o
r
d
e
r
.
m
a
p
(
|
m
u
t
 
o
r
d
e
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
r
d
e
r
.
s
e
t
_
s
w
_
s
i
d
e
b
a
r
_
e
x
p
a
n
d
e
d
(
s
w
_
s
i
d
e
b
a
r
_
e
x
p
a
n
d
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
r
d
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
e
p
a
r
e
d
.
r
e
f
r
e
s
h
_
s
i
d
e
b
a
r
_
o
r
d
e
r
(
o
r
d
e
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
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
e
r
s
i
s
t
e
n
c
e
:
:
c
o
m
m
a
n
d
s
:
:
i
n
i
t
i
a
l
_
c
a
m
p
a
i
g
n
_
s
a
v
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
e
p
a
r
e
d
.
t
a
k
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
e
r
s
i
s
t
e
n
c
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
l
a
p
s
e
d
_
c
l
o
c
k
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
p
l
a
y
b
a
c
k
 
=
 
m
a
t
c
h
 
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
a
u
d
i
o
.
s
f
x
_
p
l
a
y
e
r
.
a
s
_
m
u
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
m
a
n
a
g
e
r
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
a
u
d
i
o
_
c
a
t
a
l
o
g
(
)
,
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
(
S
o
m
e
(
s
f
x
)
,
 
S
o
m
e
(
a
s
s
e
t
s
)
,
 
S
o
m
e
(
c
a
t
a
l
o
g
)
)
 
=
>
 
S
o
m
e
(
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
f
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
m
:
:
S
o
u
n
d
P
l
a
y
b
a
c
k
I
n
p
u
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
a
t
a
l
o
g
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
i
s
t
e
n
e
r
:
 
s
o
u
n
d
_
l
i
s
t
e
n
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
_
 
=
>
 
N
o
n
e
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
m
i
n
i
m
a
p
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
m
i
n
i
m
a
p
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
a
d
m
i
t
_
r
a
d
a
r
 
=
 
|
r
e
q
u
e
s
t
,
 
t
i
c
k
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
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
i
n
i
m
a
p
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
m
u
t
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
m
i
n
i
m
a
p
|
 
m
i
n
i
m
a
p
.
a
d
m
i
t
_
r
a
d
a
r
_
e
v
e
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
,
 
t
i
c
k
,
 
S
o
m
e
(
r
u
l
e
s
)
)
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
h
a
s
_
r
a
d
a
r
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
h
a
s
_
r
a
d
a
r
;
 
 
 
 
 
 
 
 
l
e
t
 
r
a
d
a
r
_
a
n
i
m
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
r
a
d
a
r
_
a
n
i
m
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
e
t
_
t
a
c
t
i
c
a
l
_
r
a
d
a
r
 
=
 
 
 
 
 
 
 
 
 
 
 
 
|
a
v
a
i
l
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
 
 
 
 
 
 
 
 
 
 
 
 
 
s
f
x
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
 
c
r
a
t
e
:
:
a
u
d
i
o
:
:
s
f
x
:
:
S
f
x
P
l
a
y
e
r
>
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
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
m
:
:
s
e
t
_
t
a
c
t
i
c
a
l
_
r
a
d
a
r
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
a
s
_
r
a
d
a
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
a
r
_
a
n
i
m
.
a
s
_
m
u
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
f
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
v
a
i
l
a
b
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
O
n
l
y
 
A
r
e
s
 
b
o
u
n
t
y
 
o
r
 
P
r
o
d
u
c
e
C
a
s
h
D
i
s
p
l
a
y
 
s
u
m
s
 
e
m
i
t
 
t
e
x
t
,
 
s
o
 
t
h
i
s
 
r
u
n
s
 
i
n
 
e
v
e
r
y
 
g
a
m
e
.
 
 
 
 
 
 
 
 
l
e
t
 
f
l
y
i
n
g
_
c
r
e
d
i
t
s
 
=
 
&
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
f
l
y
i
n
g
_
c
r
e
d
i
t
s
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
q
u
e
u
e
_
b
o
u
n
t
y
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
e
x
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
b
o
u
n
t
y
:
:
B
o
u
n
t
y
T
e
x
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
l
y
i
n
g
_
c
r
e
d
i
t
s
.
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
a
d
m
i
t
(
s
i
m
,
 
r
u
l
e
s
,
 
t
e
x
t
)
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
b
o
u
n
d
a
r
y
 
=
 
s
u
p
e
r
:
:
f
r
a
m
e
_
e
f
f
e
c
t
s
:
:
F
r
a
m
e
C
l
i
e
n
t
B
o
u
n
d
a
r
y
:
:
n
e
w
(
 
 
 
 
 
 
 
 
 
 
 
 
p
l
a
y
b
a
c
k
,
 
 
 
 
 
 
 
 
 
 
 
 
f
i
n
i
s
h
.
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
_
n
a
m
e
.
a
s
_
d
e
r
e
f
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
a
u
d
i
o
.
s
o
u
n
d
_
e
v
e
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
a
d
m
i
t
_
r
a
d
a
r
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
t
a
c
t
i
c
a
l
_
r
a
d
a
r
(
&
m
u
t
 
s
e
t
_
t
a
c
t
i
c
a
l
_
r
a
d
a
r
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
p
l
a
n
n
i
n
g
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
p
l
a
n
n
i
n
g
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
s
e
l
e
c
t
i
o
n
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
l
a
t
e
n
c
y
_
f
u
d
g
e
(
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
.
l
a
t
e
n
c
y
_
f
u
d
g
e
(
)
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
f
r
a
m
e
_
c
h
e
c
k
s
u
m
s
(
f
r
a
m
e
_
c
h
e
c
k
s
u
m
s
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
l
i
v
e
_
n
e
t
w
o
r
k
(
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
i
v
e
_
n
e
t
w
o
r
k
.
a
s
_
m
u
t
(
)
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
s
c
e
n
a
r
i
o
_
p
a
u
s
e
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
s
c
e
n
a
r
i
o
_
p
a
u
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
c
e
n
a
r
i
o
_
e
l
a
p
s
e
d
_
c
l
o
c
k
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
_
m
o
d
e
,
 
 
 
 
 
 
 
 
 
 
 
 
o
t
h
e
r
_
l
o
c
a
l
_
p
a
u
s
e
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
s
i
d
e
b
a
r
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
s
i
d
e
b
a
r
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
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
m
u
t
 
c
a
m
p
a
i
g
n
_
s
a
v
e
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
o
u
t
c
o
m
e
_
w
a
i
t
(
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
c
e
n
a
r
i
o
_
o
u
t
c
o
m
e
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
r
e
p
l
a
y
_
p
l
a
y
b
a
c
k
(
r
e
p
l
a
y
i
n
g
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
d
e
f
e
r
r
e
d
_
v
e
r
d
i
c
t
(
d
e
f
e
r
_
v
e
r
d
i
c
t
_
t
o
_
c
l
i
p
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
e
v
a
_
t
e
x
t
(
d
e
t
a
i
l
e
d
_
e
v
a
_
t
e
x
t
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
&
m
u
t
 
f
i
n
i
s
h
.
p
r
e
f
i
x
_
e
v
a
_
t
e
x
t
)
)
 
 
 
 
 
 
 
 
.
w
i
t
h
_
q
u
i
e
t
_
s
o
u
n
d
s
(
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
a
u
d
i
o
.
q
u
i
e
t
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
s
 
=
 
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
f
o
r
_
c
l
i
e
n
t
(
&
m
u
t
 
b
o
u
n
d
a
r
y
)
 
 
 
 
 
 
 
 
 
 
 
 
.
w
i
t
h
_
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
_
s
t
r
i
p
(
&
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
_
v
i
s
i
t
s
)
 
 
 
 
 
 
 
 
 
 
 
 
.
w
i
t
h
_
b
o
u
n
t
y
_
t
e
x
t
(
&
m
u
t
 
q
u
e
u
e
_
b
o
u
n
t
y
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
f
f
e
c
t
s
 
=
 
i
f
 
o
b
s
e
r
v
i
n
g
_
c
o
m
m
a
n
d
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
e
f
f
e
c
t
s
.
w
i
t
h
_
c
o
m
m
a
n
d
_
a
p
p
l
i
e
d
(
&
m
u
t
 
c
o
m
m
a
n
d
_
a
p
p
l
i
e
d
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
e
f
f
e
c
t
s
 
 
 
 
 
 
 
 
}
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
p
l
a
y
b
a
c
k
)
 
=
 
r
e
p
l
a
y
_
p
l
a
y
b
a
c
k
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
a
t
c
h
 
p
l
a
y
b
a
c
k
.
a
d
v
a
n
c
e
(
r
t
,
 
&
m
u
t
 
e
f
f
e
c
t
s
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
S
o
m
e
(
o
u
t
p
u
t
)
)
 
=
>
 
o
u
t
p
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
N
o
n
e
)
 
=
>
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
e
r
r
o
r
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
e
s
s
a
g
e
 
=
 
f
o
r
m
a
t
!
(
"
R
e
p
l
a
y
 
f
a
i
l
e
d
:
 
{
e
r
r
o
r
:
#
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
{
m
e
s
s
a
g
e
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
f
r
o
n
t
e
n
d
.
e
x
t
e
r
n
a
l
_
l
a
u
n
c
h
_
e
r
r
o
r
 
=
 
S
o
m
e
(
m
e
s
s
a
g
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
e
t
w
o
r
k
 
=
 
r
t
.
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
.
s
e
s
s
i
o
n
(
)
.
g
a
m
e
_
m
o
d
e
(
)
.
i
s
_
n
e
t
w
o
r
k
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
m
a
t
c
h
 
r
e
s
u
m
e
.
r
u
n
(
r
t
,
 
&
d
u
e
_
c
o
m
m
a
n
d
s
,
 
t
i
c
k
_
l
a
n
e
,
 
&
m
u
t
 
e
f
f
e
c
t
s
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
a
d
v
a
n
c
e
d
)
 
=
>
 
a
d
v
a
n
c
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
e
r
r
o
r
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
o
p
_
f
a
i
l
e
d
_
f
r
a
m
e
(
s
t
a
t
e
,
 
n
e
t
w
o
r
k
,
 
&
e
r
r
o
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
;
 
 
 
 
/
/
 
T
h
e
 
t
h
r
e
a
d
'
s
 
p
a
r
t
 
o
f
 
a
 
h
a
n
d
e
d
-
o
f
f
 
f
r
a
m
e
 
c
o
u
n
t
e
d
 
i
t
s
 
c
o
s
t
;
 
t
h
e
 
e
x
c
h
a
n
g
e
 
 
 
 
/
/
 
a
d
d
s
 
n
o
 
s
e
c
o
n
d
 
s
a
m
p
l
e
.
 
 
 
 
l
e
t
 
t
i
c
k
_
c
o
s
t
 
=
 
(
r
e
s
u
m
e
 
!
=
 
F
r
a
m
e
R
e
s
u
m
e
:
:
Q
u
e
u
e
H
a
n
d
o
f
f
)
.
t
h
e
n
(
|
|
 
a
d
v
a
n
c
e
_
s
t
a
r
t
e
d
.
e
l
a
p
s
e
d
(
)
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
t
i
c
k
_
c
o
s
t
)
 
=
 
t
i
c
k
_
c
o
s
t
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
p
l
a
t
f
o
r
m
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
a
m
e
_
p
a
c
e
r
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
c
o
r
d
_
f
r
a
m
e
_
c
o
s
t
(
t
i
c
k
_
c
o
s
t
,
 
f
a
l
s
e
)
;
 
 
 
 
}
 
 
 
 
r
e
c
o
r
d
_
r
e
p
l
a
y
_
f
r
a
m
e
(
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
r
e
p
l
a
y
_
l
o
g
.
a
s
_
m
u
t
(
)
,
 
 
 
 
 
 
 
 
&
m
u
t
 
o
u
t
p
u
t
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
c
o
m
m
i
t
t
e
d
 
=
 
f
i
n
i
s
h
_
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
_
f
r
a
m
e
(
s
t
a
t
e
,
 
f
i
n
i
s
h
,
 
o
u
t
p
u
t
,
 
t
i
c
k
_
c
o
s
t
,
 
m
o
u
s
e
_
s
c
r
o
l
l
)
;
 
 
 
 
t
h
r
e
a
d
e
d
_
f
i
n
i
s
h
e
d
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
f
a
l
s
e
)
 
|
 
c
o
m
m
i
t
t
e
d
}
/
/
/
 
W
h
a
t
 
a
 
f
r
a
m
e
'
s
 
t
a
i
l
 
n
e
e
d
s
 
f
r
o
m
 
b
e
f
o
r
e
 
i
t
s
 
t
i
c
k
.
s
t
r
u
c
t
 
F
r
a
m
e
F
i
n
i
s
h
 
{
 
 
 
 
n
a
t
i
v
e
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
_
f
o
r
_
f
o
g
:
 
O
p
t
i
o
n
<
S
t
r
i
n
g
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
_
n
a
m
e
:
 
O
p
t
i
o
n
<
S
t
r
i
n
g
>
,
 
 
 
 
d
e
f
e
r
_
v
e
r
d
i
c
t
_
t
o
_
c
l
i
p
:
 
b
o
o
l
,
 
 
 
 
d
e
t
a
i
l
e
d
_
e
v
a
_
t
e
x
t
:
 
b
o
o
l
,
 
 
 
 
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
 
E
V
A
 
r
o
w
s
 
t
h
e
 
f
r
a
m
e
'
s
 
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
 
s
o
u
n
d
 
p
r
e
f
i
x
 
p
o
s
t
e
d
.
 
 
 
 
p
r
e
f
i
x
_
e
v
a
_
t
e
x
t
:
 
V
e
c
<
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
i
n
p
u
t
:
:
m
e
s
s
a
g
e
s
:
:
H
u
d
M
e
s
s
a
g
e
>
,
 
 
 
 
d
e
f
e
r
r
e
d
:
 
O
p
t
i
o
n
<
s
u
p
e
r
:
:
d
e
f
e
r
r
e
d
_
e
f
f
e
c
t
s
:
:
D
e
f
e
r
r
e
d
C
l
i
e
n
t
E
f
f
e
c
t
s
>
,
}
/
/
/
 
A
 
t
i
c
k
 
t
h
e
 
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
 
t
h
r
e
a
d
 
r
a
n
,
 
b
a
c
k
 
w
i
t
h
 
w
h
a
t
 
i
t
s
 
t
a
i
l
 
n
e
e
d
s
.
s
t
r
u
c
t
 
T
h
r
e
a
d
e
d
T
i
c
k
 
{
 
 
 
 
f
i
n
i
s
h
:
 
F
r
a
m
e
F
i
n
i
s
h
,
 
 
 
 
o
u
t
p
u
t
:
 
R
e
s
u
l
t
<
S
i
m
F
r
a
m
e
O
u
t
p
u
t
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
A
d
v
a
n
c
e
E
r
r
o
r
>
,
 
 
 
 
t
i
c
k
_
c
o
s
t
:
 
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
t
i
m
e
:
:
D
u
r
a
t
i
o
n
,
 
 
 
 
/
/
/
 
W
h
e
n
 
t
h
e
 
j
o
b
 
s
t
a
r
t
e
d
 
a
n
d
 
e
n
d
e
d
 
(
`
w
a
l
l
_
c
l
o
c
k
_
m
s
`
)
:
 
f
o
r
 
a
 
n
e
t
w
o
r
k
 
 
 
 
/
/
/
 
f
r
a
m
e
,
 
t
h
e
 
L
o
g
i
c
 
v
i
s
i
t
 
t
h
a
t
 
Q
u
e
u
e
_
A
I
 
m
e
a
s
u
r
e
s
.
 
 
 
 
l
o
g
i
c
_
m
s
:
 
(
u
6
4
,
 
u
6
4
)
,
}
f
n
 
t
a
k
e
_
t
h
r
e
a
d
e
d
_
t
i
c
k
(
 
 
 
 
h
o
s
t
:
 
&
m
u
t
 
s
u
p
e
r
:
:
s
i
m
_
h
o
s
t
:
:
S
i
m
H
o
s
t
,
 
 
 
 
r
e
p
l
a
y
_
l
o
g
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
e
p
l
a
y
L
o
g
>
,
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
h
r
e
a
d
e
d
T
i
c
k
>
 
{
 
 
 
 
l
e
t
 
r
e
s
u
l
t
 
=
 
h
o
s
t
.
t
a
k
e
_
j
o
b
_
r
e
s
u
l
t
(
)
?
;
 
 
 
 
l
e
t
 
m
u
t
 
t
i
c
k
 
=
 
*
r
e
s
u
l
t
 
 
 
 
 
 
 
 
.
d
o
w
n
c
a
s
t
:
:
<
T
h
r
e
a
d
e
d
T
i
c
k
>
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
t
h
e
 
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
 
t
h
r
e
a
d
 
r
u
n
s
 
o
n
l
y
 
f
r
a
m
e
 
t
i
c
k
s
"
)
;
 
 
 
 
i
f
 
l
e
t
 
O
k
(
o
u
t
p
u
t
)
 
=
 
&
m
u
t
 
t
i
c
k
.
o
u
t
p
u
t
 
{
 
 
 
 
 
 
 
 
r
e
c
o
r
d
_
r
e
p
l
a
y
_
f
r
a
m
e
(
r
e
p
l
a
y
_
l
o
g
,
 
o
u
t
p
u
t
)
;
 
 
 
 
}
 
 
 
 
S
o
m
e
(
t
i
c
k
)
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
:
 
a
 
f
a
i
l
e
d
 
f
r
a
m
e
 
m
u
s
t
 
n
o
t
 
c
r
a
s
h
 
t
h
e
 
g
a
m
e
.
 
A
 
p
e
e
r
'
s
 
m
a
l
f
o
r
m
e
d
/
/
/
 
e
v
e
n
t
 
r
e
a
c
h
e
s
 
h
e
r
e
 
i
n
 
a
 
L
A
N
/
o
n
l
i
n
e
 
m
a
t
c
h
,
 
a
n
d
 
m
o
d
 
o
r
 
m
a
p
 
d
a
t
a
 
t
h
e
/
/
/
 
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
 
r
e
f
u
s
e
s
 
(
a
n
 
u
n
k
n
o
w
n
 
`
M
o
v
e
m
e
n
t
Z
o
n
e
=
`
,
 
s
a
y
)
 
r
e
a
c
h
e
s
 
h
e
r
e
 
i
n
 
a
n
y
/
/
/
 
m
a
t
c
h
.
 
T
h
e
 
f
r
a
m
e
 
d
i
d
 
n
o
t
 
c
o
m
m
i
t
,
 
s
o
 
t
h
i
s
 
t
i
m
e
l
i
n
e
 
n
e
v
e
r
 
r
u
n
s
 
a
g
a
i
n
;
 
t
h
e
/
/
/
 
b
o
x
'
s
 
S
t
o
p
 
r
e
t
u
r
n
s
 
t
o
 
t
h
e
 
s
h
e
l
l
,
 
w
h
i
c
h
 
s
a
v
e
s
 
t
h
e
 
r
e
p
l
a
y
.
 
A
 
c
h
e
c
k
s
u
m
/
/
/
 
m
i
s
m
a
t
c
h
 
n
e
v
e
r
 
a
r
r
i
v
e
s
 
h
e
r
e
 
(
i
t
 
s
u
s
p
e
n
d
s
 
t
h
e
 
f
r
a
m
e
 
i
n
s
t
e
a
d
)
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
/
/
/
 
t
h
e
 
l
o
g
 
n
o
r
 
t
h
e
 
b
o
x
 
(
`
n
e
t
w
o
r
k
_
f
a
i
l
u
r
e
:
:
v
e
r
a
_
b
o
d
y
`
)
 
c
a
l
l
s
 
t
h
i
s
 
a
 
d
e
s
y
n
c
.
f
n
 
s
t
o
p
_
f
a
i
l
e
d
_
f
r
a
m
e
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
n
e
t
w
o
r
k
:
 
b
o
o
l
,
 
e
r
r
o
r
:
 
&
d
y
n
 
s
t
d
:
:
f
m
t
:
:
D
i
s
p
l
a
y
)
 
{
 
 
 
 
i
f
 
n
e
t
w
o
r
k
 
{
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
N
e
t
w
o
r
k
 
m
a
t
c
h
 
s
t
o
p
p
e
d
 
b
y
 
a
n
 
e
r
r
o
r
,
 
n
o
t
 
a
 
d
e
s
y
n
c
:
 
{
e
r
r
o
r
}
"
)
;
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
M
a
t
c
h
 
s
t
o
p
p
e
d
 
b
y
 
a
 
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
 
e
r
r
o
r
:
 
{
e
r
r
o
r
}
"
)
;
 
 
 
 
}
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
f
r
a
m
e
_
s
t
o
p
p
e
d
 
=
 
t
r
u
e
;
}
/
/
/
 
F
i
n
i
s
h
 
t
h
e
 
t
i
c
k
 
t
h
e
 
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
 
t
h
r
e
a
d
 
r
a
n
,
 
w
a
i
t
i
n
g
 
f
o
r
 
i
t
 
i
f
 
i
t
 
s
t
i
l
l
/
/
/
 
r
u
n
s
.
 
`
N
o
n
e
`
 
w
h
e
n
 
n
o
 
t
i
c
k
 
w
a
s
 
o
u
t
;
 
e
l
s
e
 
w
h
e
t
h
e
r
 
i
t
 
c
o
m
m
i
t
t
e
d
.
f
n
 
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
t
i
c
k
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
m
o
u
s
e
_
s
c
r
o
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
f
3
2
,
 
f
3
2
)
>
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
b
o
o
l
>
 
{
 
 
 
 
l
e
t
 
a
c
t
i
v
e
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
;
 
 
 
 
l
e
t
 
t
i
c
k
 
=
 
t
a
k
e
_
t
h
r
e
a
d
e
d
_
t
i
c
k
(
 
 
 
 
 
 
 
 
&
m
u
t
 
a
c
t
i
v
e
.
s
i
m
_
r
u
n
t
i
m
e
,
 
 
 
 
 
 
 
 
a
c
t
i
v
e
.
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
.
r
e
p
l
a
y
_
l
o
g
.
a
s
_
m
u
t
(
)
,
 
 
 
 
)
?
;
 
 
 
 
S
o
m
e
(
f
i
n
i
s
h
_
t
h
r
e
a
d
e
d
_
o
u
t
p
u
t
(
s
t
a
t
e
,
 
t
i
c
k
,
 
m
o
u
s
e
_
s
c
r
o
l
l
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
_
t
h
r
e
a
d
e
d
_
o
u
t
p
u
t
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
t
i
c
k
:
 
T
h
r
e
a
d
e
d
T
i
c
k
,
 
 
 
 
m
o
u
s
e
_
s
c
r
o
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
f
3
2
,
 
f
3
2
)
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
 
T
h
r
e
a
d
e
d
T
i
c
k
 
{
 
 
 
 
 
 
 
 
f
i
n
i
s
h
,
 
 
 
 
 
 
 
 
o
u
t
p
u
t
,
 
 
 
 
 
 
 
 
t
i
c
k
_
c
o
s
t
,
 
 
 
 
 
 
 
 
l
o
g
i
c
_
m
s
:
 
(
l
o
g
i
c
_
s
t
a
r
t
e
d
_
m
s
,
 
l
o
g
i
c
_
f
i
n
i
s
h
e
d
_
m
s
)
,
 
 
 
 
}
 
=
 
t
i
c
k
;
 
 
 
 
l
e
t
 
n
e
t
w
o
r
k
 
=
 
f
i
n
i
s
h
 
 
 
 
 
 
 
 
.
d
e
f
e
r
r
e
d
 
 
 
 
 
 
 
 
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
d
e
f
e
r
r
e
d
|
 
d
e
f
e
r
r
e
d
.
h
a
n
d
s
_
o
f
f
_
q
u
e
u
e
(
)
)
;
 
 
 
 
l
e
t
 
o
u
t
p
u
t
 
=
 
m
a
t
c
h
 
o
u
t
p
u
t
 
{
 
 
 
 
 
 
 
 
O
k
(
o
u
t
p
u
t
)
 
=
>
 
o
u
t
p
u
t
,
 
 
 
 
 
 
 
 
E
r
r
(
e
r
r
o
r
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
o
p
_
f
a
i
l
e
d
_
f
r
a
m
e
(
s
t
a
t
e
,
 
n
e
t
w
o
r
k
,
 
&
e
r
r
o
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
}
;
 
 
 
 
/
/
 
M
a
i
n
T
i
c
k
5
5
D
3
D
A
/
5
5
D
E
0
D
 
t
i
m
e
s
 
t
h
e
 
L
o
g
i
c
 
v
i
s
i
t
 
u
p
 
t
o
 
Q
u
e
u
e
_
A
I
.
 
I
t
 
r
a
n
 
o
n
 
 
 
 
/
/
 
t
h
e
 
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
 
t
h
r
e
a
d
,
 
n
o
t
 
u
n
t
i
l
 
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
 
r
e
s
u
m
e
s
 
t
h
e
 
e
x
c
h
a
n
g
e
,
 
 
 
 
/
/
 
w
h
o
s
e
 
o
w
n
 
f
i
n
i
s
h
 
t
h
e
n
 
f
i
n
d
s
 
t
h
e
 
s
a
m
p
l
e
 
t
a
k
e
n
.
 
 
 
 
i
f
 
o
u
t
p
u
t
.
n
e
t
w
o
r
k
_
w
a
i
t
i
n
g
 
 
 
 
 
 
 
 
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
l
i
v
e
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
i
v
e
_
n
e
t
w
o
r
k
.
a
s
_
m
u
t
(
)
 
 
 
 
{
 
 
 
 
 
 
 
 
l
i
v
e
.
b
e
g
i
n
_
p
r
o
c
e
s
s
i
n
g
(
l
o
g
i
c
_
s
t
a
r
t
e
d
_
m
s
 
a
s
 
u
3
2
)
;
 
 
 
 
 
 
 
 
l
i
v
e
.
f
i
n
i
s
h
_
p
r
o
c
e
s
s
i
n
g
(
l
o
g
i
c
_
f
i
n
i
s
h
e
d
_
m
s
 
a
s
 
u
3
2
)
;
 
 
 
 
}
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
p
l
a
t
f
o
r
m
 
 
 
 
 
 
 
 
.
f
r
a
m
e
_
p
a
c
e
r
 
 
 
 
 
 
 
 
.
r
e
c
o
r
d
_
f
r
a
m
e
_
c
o
s
t
(
t
i
c
k
_
c
o
s
t
,
 
t
r
u
e
)
;
 
 
 
 
l
e
t
 
c
o
m
m
i
t
t
e
d
 
=
 
f
i
n
i
s
h
_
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
_
f
r
a
m
e
(
s
t
a
t
e
,
 
f
i
n
i
s
h
,
 
o
u
t
p
u
t
,
 
S
o
m
e
(
t
i
c
k
_
c
o
s
t
)
,
 
m
o
u
s
e
_
s
c
r
o
l
l
)
;
 
 
 
 
/
/
 
T
h
e
 
d
r
a
w
 
l
e
f
t
 
t
h
i
s
 
t
i
c
k
'
s
 
r
a
d
a
r
-
t
e
r
r
a
i
n
 
m
a
r
k
s
 
w
i
t
h
 
i
t
 
 
 
 
/
/
 
(
`
A
p
p
:
:
d
r
a
i
n
_
r
a
d
a
r
_
t
e
r
r
a
i
n
_
m
a
r
k
s
`
)
;
 
t
h
e
y
 
g
o
 
t
o
 
t
h
e
 
m
i
n
i
m
a
p
 
n
o
w
.
 
 
 
 
d
r
a
i
n
_
r
a
d
a
r
_
t
e
r
r
a
i
n
_
m
a
r
k
s
(
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
)
;
 
 
 
 
/
/
 
A
 
n
e
t
w
o
r
k
 
f
r
a
m
e
 
s
t
o
p
p
e
d
 
a
t
 
Q
u
e
u
e
_
A
I
 
o
n
 
t
h
e
 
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
 
t
h
r
e
a
d
;
 
i
t
s
 
 
 
 
/
/
 
e
x
c
h
a
n
g
e
,
 
d
i
s
p
a
t
c
h
 
a
n
d
 
c
o
m
m
i
t
 
c
o
n
t
i
n
u
e
 
h
e
r
e
,
 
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
 
s
e
s
s
i
o
n
.
 
 
 
 
i
f
 
!
p
e
n
d
i
n
g
_
n
e
t
w
o
r
k
_
w
a
i
t
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
c
o
m
m
i
t
t
e
d
;
 
 
 
 
}
 
 
 
 
a
d
v
a
n
c
e
_
o
n
e
_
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
_
f
r
a
m
e
(
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
,
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
F
r
a
m
e
R
e
s
u
m
e
:
:
Q
u
e
u
e
H
a
n
d
o
f
f
,
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
)
 
|
 
c
o
m
m
i
t
t
e
d
}
f
n
 
p
e
n
d
i
n
g
_
n
e
t
w
o
r
k
_
w
a
i
t
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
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
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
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
r
t
|
 
r
t
.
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
.
p
e
n
d
i
n
g
_
n
e
t
w
o
r
k
_
w
a
i
t
(
)
)
}
/
/
/
 
A
 
f
r
a
m
e
 
w
h
o
s
e
 
c
l
i
e
n
t
 
w
r
i
t
e
s
 
a
r
e
 
r
e
c
o
r
d
e
d
 
(
[
`
s
u
p
e
r
:
:
d
e
f
e
r
r
e
d
_
e
f
f
e
c
t
s
`
]
)
:
/
/
/
 
i
t
 
b
o
r
r
o
w
s
 
n
o
 
a
p
p
 
s
t
a
t
e
,
 
s
o
 
i
t
 
c
a
n
 
r
u
n
 
o
n
 
t
h
e
 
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
 
t
h
r
e
a
d
.
f
n
 
r
u
n
_
d
e
f
e
r
r
e
d
_
t
i
c
k
(
 
 
 
 
r
t
:
 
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
r
u
n
t
i
m
e
:
:
S
i
m
R
u
n
t
i
m
e
,
 
 
 
 
d
e
f
e
r
r
e
d
:
 
&
m
u
t
 
s
u
p
e
r
:
:
d
e
f
e
r
r
e
d
_
e
f
f
e
c
t
s
:
:
D
e
f
e
r
r
e
d
C
l
i
e
n
t
E
f
f
e
c
t
s
,
 
 
 
 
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
_
v
i
s
i
t
s
:
 
&
[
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
P
r
o
d
u
c
t
i
o
n
F
a
c
t
o
r
y
V
i
s
i
t
]
,
 
 
 
 
d
u
e
_
c
o
m
m
a
n
d
s
:
 
&
[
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
m
a
n
d
:
:
C
o
m
m
a
n
d
E
n
v
e
l
o
p
e
]
,
 
 
 
 
t
i
c
k
_
l
a
n
e
:
 
T
i
c
k
L
a
n
e
,
 
 
 
 
r
e
s
u
m
e
:
 
F
r
a
m
e
R
e
s
u
m
e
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
S
i
m
F
r
a
m
e
O
u
t
p
u
t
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
A
d
v
a
n
c
e
E
r
r
o
r
>
 
{
 
 
 
 
/
/
 
S
o
u
n
d
 
p
l
a
y
s
 
f
r
o
m
 
t
h
e
 
f
r
a
m
e
 
t
a
i
l
;
 
r
e
p
l
a
y
,
 
t
h
e
 
i
n
i
t
i
a
l
 
s
a
v
e
 
a
n
d
 
c
o
m
m
a
n
d
 
 
 
 
/
/
 
l
o
g
s
 
n
e
v
e
r
 
r
e
a
c
h
 
t
h
i
s
 
p
a
t
h
,
 
a
n
d
 
a
 
n
e
t
w
o
r
k
 
f
r
a
m
e
 
s
t
o
p
s
 
a
t
 
Q
u
e
u
e
_
A
I
.
 
 
 
 
l
e
t
 
m
u
t
 
e
f
f
e
c
t
s
 
=
 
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
f
o
r
_
c
l
i
e
n
t
(
d
e
f
e
r
r
e
d
)
.
w
i
t
h
_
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
_
s
t
r
i
p
(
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
_
v
i
s
i
t
s
)
;
 
 
 
 
r
e
s
u
m
e
.
r
u
n
(
r
t
,
 
d
u
e
_
c
o
m
m
a
n
d
s
,
 
t
i
c
k
_
l
a
n
e
,
 
&
m
u
t
 
e
f
f
e
c
t
s
)
}
/
/
/
 
C
o
l
l
e
c
t
 
t
h
e
 
H
U
D
 
f
a
c
t
s
 
c
a
r
r
i
e
d
 
b
y
 
t
h
i
s
 
v
i
s
i
t
'
s
 
s
o
u
n
d
 
b
a
t
c
h
,
 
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
/
/
/
 
o
f
 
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
 
a
u
d
i
o
 
w
a
s
 
a
l
r
e
a
d
y
 
d
e
l
i
v
e
r
e
d
 
b
y
 
t
h
e
 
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
 
b
o
u
n
d
a
r
y
.
f
n
 
f
r
a
m
e
_
h
u
d
_
m
e
s
s
a
g
e
s
(
 
 
 
 
o
u
t
p
u
t
:
 
&
S
i
m
F
r
a
m
e
O
u
t
p
u
t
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
&
s
t
r
>
,
)
 
-
>
 
V
e
c
<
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
i
n
p
u
t
:
:
m
e
s
s
a
g
e
s
:
:
H
u
d
M
e
s
s
a
g
e
>
 
{
 
 
 
 
l
e
t
 
e
v
e
n
t
s
 
=
 
&
o
u
t
p
u
t
.
s
o
u
n
d
_
e
v
e
n
t
s
;
 
 
 
 
l
e
t
 
m
u
t
 
m
e
s
s
a
g
e
s
 
=
 
s
u
p
e
r
:
:
s
o
u
n
d
_
d
i
s
p
a
t
c
h
:
:
h
u
d
_
m
e
s
s
a
g
e
s
(
e
v
e
n
t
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
)
;
 
 
 
 
i
f
 
r
u
l
e
s
.
a
r
e
s
_
f
o
r
m
(
)
 
{
 
 
 
 
 
 
 
 
m
e
s
s
a
g
e
s
.
e
x
t
e
n
d
(
s
u
p
e
r
:
:
s
o
u
n
d
_
d
i
s
p
a
t
c
h
:
:
a
r
e
s
_
s
u
p
e
r
w
e
a
p
o
n
_
m
e
s
s
a
g
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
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
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
}
 
 
 
 
/
/
 
T
h
e
 
s
i
m
 
f
i
l
l
s
 
t
h
e
s
e
 
l
a
b
e
l
s
 
o
n
l
y
 
w
h
e
n
 
A
r
e
s
 
p
l
a
y
s
.
 
 
 
 
m
e
s
s
a
g
e
s
.
e
x
t
e
n
d
(
s
u
p
e
r
:
:
s
o
u
n
d
_
d
i
s
p
a
t
c
h
:
:
a
r
e
s
_
t
e
c
h
_
c
a
p
t
u
r
e
_
m
e
s
s
a
g
e
s
(
 
 
 
 
 
 
 
 
e
v
e
n
t
s
,
 
 
 
 
 
 
 
 
s
i
m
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
 
 
 
 
)
)
;
 
 
 
 
m
e
s
s
a
g
e
s
}
/
/
/
 
T
h
e
 
f
r
a
m
e
 
t
a
i
l
 
o
n
 
t
h
e
 
m
a
i
n
 
t
h
r
e
a
d
:
 
t
h
e
 
c
l
i
e
n
t
 
t
a
k
e
s
 
t
h
e
 
t
i
c
k
'
s
 
o
u
t
p
u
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
_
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
_
f
r
a
m
e
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
 
 
 
f
i
n
i
s
h
:
 
F
r
a
m
e
F
i
n
i
s
h
,
 
 
 
 
m
u
t
 
o
u
t
p
u
t
:
 
S
i
m
F
r
a
m
e
O
u
t
p
u
t
,
 
 
 
 
t
i
c
k
_
c
o
s
t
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
u
t
i
l
:
:
t
i
m
e
:
:
D
u
r
a
t
i
o
n
>
,
 
 
 
 
m
o
u
s
e
_
s
c
r
o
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
f
3
2
,
 
f
3
2
)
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
 
F
r
a
m
e
F
i
n
i
s
h
 
{
 
 
 
 
 
 
 
 
n
a
t
i
v
e
_
f
r
a
m
e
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
_
f
o
r
_
f
o
g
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
_
n
a
m
e
,
 
 
 
 
 
 
 
 
d
e
f
e
r
_
v
e
r
d
i
c
t
_
t
o
_
c
l
i
p
,
 
 
 
 
 
 
 
 
d
e
t
a
i
l
e
d
_
e
v
a
_
t
e
x
t
,
 
 
 
 
 
 
 
 
m
u
t
 
p
r
e
f
i
x
_
e
v
a
_
t
e
x
t
,
 
 
 
 
 
 
 
 
d
e
f
e
r
r
e
d
,
 
 
 
 
}
 
=
 
f
i
n
i
s
h
;
 
 
 
 
l
e
t
 
m
u
t
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
=
 
f
a
l
s
e
;
 
 
 
 
l
e
t
 
m
u
t
 
d
r
a
i
n
e
d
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
u
t
p
u
t
s
:
 
V
e
c
<
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
>
 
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
 
d
r
a
i
n
e
d
_
c
o
m
b
a
t
_
l
i
g
h
t
s
 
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
 
f
r
a
m
e
_
o
v
e
r
l
a
y
_
u
p
d
a
t
e
s
 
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
 
f
r
a
m
e
_
o
v
e
r
l
a
y
_
r
e
m
o
v
a
l
s
:
 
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
 
t
r
i
g
g
e
r
_
e
f
f
e
c
t
s
:
 
V
e
c
<
T
r
i
g
g
e
r
E
f
f
e
c
t
>
 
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
a
m
e
r
a
_
l
o
g
i
c
_
f
r
a
m
e
:
 
O
p
t
i
o
n
<
u
3
2
>
 
=
 
N
o
n
e
;
 
 
 
 
l
e
t
 
m
u
t
 
h
u
d
_
m
e
s
s
a
g
e
s
 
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
 
 
 
 
/
/
 
C
a
r
r
i
e
d
 
o
u
t
 
o
f
 
t
h
e
 
s
i
m
 
b
o
r
r
o
w
 
s
o
 
t
h
e
 
c
e
n
s
u
s
 
c
a
n
 
r
e
a
d
 
`
s
t
a
t
e
`
 
f
r
e
e
l
y
 
b
e
l
o
w
.
 
 
 
 
l
e
t
 
m
u
t
 
c
e
n
s
u
s
_
t
i
c
k
:
 
O
p
t
i
o
n
<
u
6
4
>
 
=
 
N
o
n
e
;
 
 
 
 
/
/
 
R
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
 
w
o
r
l
d
 
i
s
 
b
o
r
r
o
w
e
d
 
f
o
r
 
w
r
i
t
i
n
g
 
b
e
l
o
w
.
 
 
 
 
#
[
c
f
g
(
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
l
e
m
e
t
r
y
-
d
a
s
h
b
o
a
r
d
"
)
]
 
 
 
 
l
e
t
 
t
e
l
e
m
e
t
r
y
_
b
u
d
g
e
t
_
m
s
 
=
 
s
u
p
e
r
:
:
n
e
t
w
o
r
k
_
m
a
t
c
h
:
:
g
a
m
e
_
f
r
a
m
e
_
m
s
(
s
t
a
t
e
)
;
 
 
 
 
{
 
 
 
 
 
 
 
 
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
r
t
,
 
_
)
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
t
i
c
k
_
p
a
r
t
s
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
c
r
e
e
n
_
s
h
a
k
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
p
p
l
y
_
u
p
d
a
t
e
s
(
&
o
u
t
p
u
t
.
s
c
r
e
e
n
_
s
h
a
k
e
_
u
p
d
a
t
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
h
u
d
_
m
e
s
s
a
g
e
s
 
=
 
f
r
a
m
e
_
h
u
d
_
m
e
s
s
a
g
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
o
u
t
p
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
t
.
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
t
.
r
e
s
o
u
r
c
e
s
.
r
u
l
e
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
_
n
a
m
e
.
a
s
_
d
e
r
e
f
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
o
u
t
p
u
t
.
o
u
t
c
o
m
e
_
w
a
i
t
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
H
o
u
s
e
4
F
8
6
0
B
/
4
F
8
7
3
2
 
p
a
u
s
e
s
 
a
f
t
e
r
 
M
P
l
a
y
e
r
_
D
e
f
e
a
t
e
d
 
h
a
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
l
r
e
a
d
y
 
p
o
s
t
e
d
 
i
t
s
 
t
e
x
t
 
(
4
F
C
2
7
1
/
4
F
C
3
4
F
)
.
 
T
h
e
 
s
i
m
 
h
a
n
d
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
o
f
f
 
t
h
i
s
 
s
o
u
n
d
 
b
a
t
c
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
 
r
e
s
u
m
e
d
 
H
o
u
s
e
 
w
o
n
'
t
 
r
e
t
u
r
n
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
u
d
_
m
e
s
s
a
g
e
s
.
e
x
t
e
n
d
(
p
r
e
f
i
x
_
e
v
a
_
t
e
x
t
.
d
r
a
i
n
(
.
.
)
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
d
e
f
e
r
r
e
d
)
 
=
 
d
e
f
e
r
r
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
d
e
f
e
r
r
e
d
 
f
r
a
m
e
 
h
a
s
 
n
o
 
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
 
b
o
u
n
d
a
r
y
:
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
s
o
u
n
d
 
f
a
c
t
s
 
o
f
 
t
h
i
s
 
v
i
s
i
t
,
 
w
h
i
c
h
 
t
h
e
 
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
 
h
a
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
l
r
e
a
d
y
 
h
a
n
d
e
d
 
o
v
e
r
,
 
a
r
e
 
d
e
l
i
v
e
r
e
d
 
h
e
r
e
 
i
n
s
t
e
a
d
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
i
m
 
=
 
&
r
t
.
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
 
&
r
t
.
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
a
d
a
r
_
f
r
a
m
e
 
=
 
s
i
m
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
i
n
i
m
a
p
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
m
i
n
i
m
a
p
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
a
d
m
i
t
_
r
a
d
a
r
 
=
 
|
r
e
q
u
e
s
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
r
a
d
a
r
:
:
R
a
d
a
r
E
v
e
n
t
R
e
q
u
e
s
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
i
n
i
m
a
p
.
a
s
_
m
u
t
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
m
i
n
i
m
a
p
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
i
n
i
m
a
p
.
a
d
m
i
t
_
r
a
d
a
r
_
e
v
e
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
,
 
r
a
d
a
r
_
f
r
a
m
e
,
 
S
o
m
e
(
r
u
l
e
s
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
e
l
i
v
e
r
e
d
 
=
 
o
u
t
p
u
t
.
s
o
u
n
d
_
e
v
e
n
t
s
_
d
e
l
i
v
e
r
e
d
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
q
u
i
e
t
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
a
u
d
i
o
.
q
u
i
e
t
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
s
o
u
n
d
_
d
i
s
p
a
t
c
h
:
:
d
i
s
p
a
t
c
h
_
s
i
m
_
s
o
u
n
d
_
e
v
e
n
t
s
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
t
a
k
e
(
&
m
u
t
 
o
u
t
p
u
t
.
s
o
u
n
d
_
e
v
e
n
t
s
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
k
i
p
(
d
e
l
i
v
e
r
e
d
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
e
v
e
n
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
!
(
d
e
f
e
r
_
v
e
r
d
i
c
t
_
t
o
_
c
l
i
p
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
m
a
t
c
h
e
s
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
n
t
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
S
o
u
n
d
E
v
e
n
t
:
:
M
a
t
c
h
O
u
t
c
o
m
e
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
q
u
i
e
t
.
a
d
m
i
t
(
e
v
e
n
t
,
 
r
a
d
a
r
_
f
r
a
m
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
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
_
n
a
m
e
.
a
s
_
d
e
r
e
f
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
a
d
m
i
t
_
r
a
d
a
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
a
u
d
i
o
.
s
o
u
n
d
_
e
v
e
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
t
a
i
l
e
d
_
e
v
a
_
t
e
x
t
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
&
m
u
t
 
h
u
d
_
m
e
s
s
a
g
e
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
I
t
s
 
c
l
i
e
n
t
 
w
r
i
t
e
s
,
 
t
h
e
 
o
u
t
c
o
m
e
 
w
a
i
t
 
i
t
 
p
o
l
l
e
d
 
a
m
o
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
m
,
 
s
t
i
l
l
 
r
e
a
c
h
 
t
h
e
i
r
 
o
w
n
e
r
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
f
e
r
r
e
d
.
a
p
p
l
y
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
m
e
s
s
a
g
e
 
i
n
 
h
u
d
_
m
e
s
s
a
g
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
m
e
s
s
a
g
e
s
:
:
p
o
s
t
_
h
u
d
_
m
e
s
s
a
g
e
(
s
t
a
t
e
,
 
m
e
s
s
a
g
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
n
e
t
w
o
r
k
 
f
r
a
m
e
 
r
e
s
u
m
e
d
 
a
f
t
e
r
 
t
h
e
 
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
 
t
h
r
e
a
d
'
s
 
L
o
g
i
c
 
h
a
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
i
t
s
 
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
a
t
 
t
h
r
e
a
d
'
s
 
p
a
r
t
;
 
t
h
e
 
e
x
c
h
a
n
g
e
 
a
d
d
s
 
n
o
 
s
a
m
p
l
e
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
i
c
k
_
c
o
s
t
)
 
=
 
t
i
c
k
_
c
o
s
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
t
i
c
k
_
m
s
 
=
 
t
i
c
k
_
c
o
s
t
.
a
s
_
s
e
c
s
_
f
3
2
(
)
 
*
 
1
0
0
0
.
0
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
C
a
p
t
u
r
e
 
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
 
t
i
c
k
'
s
 
S
I
M
 
s
n
a
p
s
h
o
t
 
w
h
i
l
e
 
t
h
e
 
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
i
s
 
h
o
m
e
 
(
t
h
i
s
 
i
s
 
t
h
e
 
t
i
c
k
 
t
a
i
l
)
.
 
T
h
e
 
p
e
r
f
 
r
e
c
o
r
d
e
r
 
r
e
a
d
s
 
t
h
i
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
t
 
p
r
e
s
e
n
t
 
t
i
m
e
,
 
w
h
e
n
 
t
h
e
 
r
u
n
t
i
m
e
 
m
a
y
 
b
e
 
l
e
n
t
 
t
o
 
t
h
e
 
S
I
M
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
r
e
a
d
 
a
n
d
 
`
h
o
m
e
_
r
u
n
t
i
m
e
(
)
`
 
i
s
 
N
o
n
e
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
#
[
c
f
g
(
f
e
a
t
u
r
e
 
=
 
"
p
e
r
f
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
a
p
p
:
:
d
i
a
g
n
o
s
t
i
c
s
:
:
p
e
r
f
_
r
e
c
o
r
d
e
r
:
:
P
e
r
f
T
i
c
k
S
n
a
p
s
h
o
t
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
i
m
 
=
 
r
t
.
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
.
f
r
a
m
e
_
p
r
o
f
i
l
e
(
)
.
l
a
s
t
_
f
r
a
m
e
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
 
=
 
r
t
.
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
.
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
_
s
t
a
t
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
d
i
a
g
.
p
e
r
f
_
l
a
s
t
_
t
i
c
k
 
=
 
S
o
m
e
(
P
e
r
f
T
i
c
k
S
n
a
p
s
h
o
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
:
 
r
t
.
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
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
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
 
r
t
.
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
.
s
e
s
s
i
o
n
(
)
.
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
s
:
 
r
t
.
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
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
s
:
 
r
t
.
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
.
h
o
u
s
e
s
(
)
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
t
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
n
e
t
w
o
r
k
_
q
u
a
l
i
t
y
.
r
e
c
o
r
d
_
t
i
c
k
(
t
i
c
k
_
m
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
r
e
l
a
y
'
s
 
p
a
c
e
 
r
e
p
o
r
t
s
 
c
a
r
r
y
 
t
h
e
 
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
'
s
 
o
w
n
 
c
o
s
t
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
l
i
v
e
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
l
i
v
e
_
n
e
t
w
o
r
k
.
a
s
_
m
u
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
i
v
e
.
r
e
c
o
r
d
_
t
i
c
k
_
c
o
s
t
(
t
i
c
k
_
c
o
s
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
#
[
c
f
g
(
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
l
e
m
e
t
r
y
-
d
a
s
h
b
o
a
r
d
"
)
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
t
i
c
k
 
=
 
r
t
.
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
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
e
n
t
i
t
i
e
s
 
=
 
r
t
.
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
l
e
n
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
h
o
u
s
e
s
 
=
 
r
t
.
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
.
h
o
u
s
e
s
(
)
.
l
e
n
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
r
t
.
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
.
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
_
s
t
a
t
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
t
e
l
e
m
e
t
r
y
_
t
i
m
i
n
g
.
p
u
s
h
(
t
i
c
k
_
m
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
e
l
e
m
e
t
r
y
_
h
i
s
t
o
r
y
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
c
o
r
d
_
t
i
c
k
(
t
i
c
k
,
 
t
i
c
k
_
m
s
,
 
e
n
t
i
t
i
e
s
,
 
h
o
u
s
e
s
,
 
b
a
t
c
h
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
r
e
p
o
r
t
 
p
o
i
n
t
 
c
l
o
s
e
s
 
t
h
e
 
p
r
o
f
i
l
i
n
g
 
w
i
n
d
o
w
,
 
s
o
 
i
t
 
c
o
v
e
r
s
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
f
i
v
e
 
s
e
c
o
n
d
s
 
s
i
n
c
e
 
t
h
e
 
p
r
e
v
i
o
u
s
 
p
o
i
n
t
 
r
a
t
h
e
r
 
t
h
a
n
 
t
h
e
 
w
h
o
l
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
m
a
t
c
h
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
t
e
l
e
m
e
t
r
y
:
:
R
e
p
o
r
t
H
i
s
t
o
r
y
:
:
d
u
e
(
t
i
c
k
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
t
i
m
i
n
g
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
e
l
e
m
e
t
r
y
_
t
i
m
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
u
m
m
a
r
i
z
e
(
t
e
l
e
m
e
t
r
y
_
b
u
d
g
e
t
_
m
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
i
m
i
n
g
.
f
p
s
 
=
 
s
t
a
t
e
.
d
i
a
g
.
f
r
a
m
e
_
t
i
m
e
r
.
f
p
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
i
m
i
n
g
.
t
i
c
k
_
h
z
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
e
l
e
m
e
t
r
y
_
t
i
c
k
_
r
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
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
u
t
i
l
:
:
t
i
m
e
:
:
I
n
s
t
a
n
t
:
:
n
o
w
(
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
o
i
n
t
 
=
 
r
t
.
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
.
r
e
p
o
r
t
_
p
o
i
n
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
o
i
n
t
.
t
i
m
i
n
g
 
=
 
S
o
m
e
(
t
i
m
i
n
g
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
o
i
n
t
.
r
e
n
d
e
r
 
=
 
s
t
a
t
e
.
d
i
a
g
.
r
e
n
d
e
r
_
t
i
m
i
n
g
.
r
e
p
o
r
t
(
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
r
e
p
o
r
t
)
 
=
 
p
o
i
n
t
.
r
e
n
d
e
r
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
d
i
a
g
.
r
e
n
d
e
r
_
r
e
p
o
r
t
_
c
a
c
h
e
 
=
 
S
o
m
e
(
r
e
p
o
r
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
r
e
p
o
r
t
_
h
i
s
t
o
r
y
.
p
u
s
h
(
p
o
i
n
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
t
.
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
.
r
e
s
e
t
_
f
r
a
m
e
_
p
r
o
f
i
l
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
d
i
a
g
.
r
e
n
d
e
r
_
t
i
m
i
n
g
 
=
 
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
S
i
m
F
r
a
m
e
O
u
t
p
u
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
:
 
t
i
c
k
_
r
e
s
u
l
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
i
g
g
e
r
_
e
f
f
e
c
t
s
:
 
f
r
a
m
e
_
t
r
i
g
g
e
r
_
e
f
f
e
c
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
u
t
p
u
t
s
:
 
f
r
a
m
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
u
t
p
u
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
_
u
p
d
a
t
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
_
r
e
m
o
v
a
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
_
e
v
e
n
t
s
:
 
f
r
a
m
e
_
s
o
u
n
d
_
e
v
e
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
o
u
n
d
_
e
v
e
n
t
s
_
d
e
l
i
v
e
r
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
m
b
a
t
_
l
i
g
h
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
i
g
h
t
i
n
g
_
e
v
e
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
u
l
t
i
p
l
a
y
e
r
_
c
h
e
c
k
s
u
m
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
 
 
 
 
 
 
 
 
 
 
 
 
}
 
=
 
o
u
t
p
u
t
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
Q
u
e
u
e
_
A
I
 
a
l
r
e
a
d
y
 
p
u
b
l
i
s
h
e
d
 
t
h
i
s
 
c
h
e
c
k
s
u
m
 
t
o
 
t
h
e
 
p
r
o
c
e
s
s
 
s
e
s
s
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
e
f
o
r
e
 
i
n
-
f
r
a
m
e
 
F
R
A
M
E
I
N
F
O
 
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
s
.
 
K
e
e
p
 
t
h
e
 
o
u
t
p
u
t
 
f
o
r
 
o
t
h
e
r
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
c
o
n
s
u
m
e
r
s
 
w
i
t
h
o
u
t
 
r
e
c
o
r
d
i
n
g
 
i
t
 
a
 
s
e
c
o
n
d
 
t
i
m
e
 
h
e
r
e
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
_
 
=
 
m
u
l
t
i
p
l
a
y
e
r
_
c
h
e
c
k
s
u
m
;
 
 
 
 
 
 
 
 
 
 
 
 
c
a
m
e
r
a
_
l
o
g
i
c
_
f
r
a
m
e
 
=
 
f
r
a
m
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
u
t
p
u
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
y
(
|
o
u
t
p
u
t
|
 
m
a
t
c
h
e
s
!
(
o
u
t
p
u
t
,
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
L
o
g
i
c
V
i
s
i
t
)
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
n
a
t
i
v
e
_
f
r
a
m
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
e
s
o
u
r
c
e
s
 
=
 
&
r
t
.
r
e
s
o
u
r
c
e
s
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
u
r
c
e
s
.
t
e
r
r
a
i
n
_
t
e
m
p
l
a
t
e
.
a
s
_
r
e
f
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
l
i
g
h
t
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
p
p
l
y
_
e
v
e
n
t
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
 
&
l
i
g
h
t
i
n
g
_
e
v
e
n
t
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
i
m
 
=
 
&
m
u
t
 
r
t
.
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
;
 
 
 
 
 
 
 
 
 
 
 
 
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
 
w
h
o
s
e
 
l
o
o
k
 
t
h
e
 
t
i
c
k
 
c
h
a
n
g
e
d
,
 
f
o
r
 
t
h
e
 
a
t
l
a
s
 
c
h
e
c
k
 
a
t
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
t
a
i
l
.
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
t
l
a
s
_
c
h
e
c
k
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
o
t
e
(
s
i
m
.
t
a
k
e
_
l
o
o
k
s
(
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
t
r
i
g
g
e
r
_
e
f
f
e
c
t
s
 
=
 
f
r
a
m
e
_
t
r
i
g
g
e
r
_
e
f
f
e
c
t
s
;
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
_
o
v
e
r
l
a
y
_
u
p
d
a
t
e
s
 
=
 
o
v
e
r
l
a
y
_
u
p
d
a
t
e
s
;
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
_
o
v
e
r
l
a
y
_
r
e
m
o
v
a
l
s
 
=
 
o
v
e
r
l
a
y
_
r
e
m
o
v
a
l
s
;
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
=
 
t
i
c
k
_
r
e
s
u
l
t
.
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
t
i
c
k
_
r
e
s
u
l
t
.
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
r
a
i
n
e
d
_
c
o
m
b
a
t
_
l
i
g
h
t
s
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
c
o
m
b
a
t
_
l
i
g
h
t
s
:
:
m
a
t
e
r
i
a
l
i
z
e
_
c
o
m
b
a
t
_
l
i
g
h
t
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
m
b
a
t
_
l
i
g
h
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
)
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
_
g
a
m
e
_
o
p
t
i
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
d
e
t
a
i
l
_
l
e
v
e
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
d
e
t
a
i
l
.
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
P
a
r
i
t
y
 
c
a
p
t
u
r
e
,
 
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
.
 
T
h
e
 
s
i
m
 
h
a
s
 
a
l
r
e
a
d
y
 
f
i
n
a
l
i
z
e
d
 
a
l
l
 
 
 
 
 
 
 
 
 
 
 
 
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
a
t
i
v
e
 
a
n
i
m
a
t
i
o
n
 
a
n
d
 
p
a
r
t
i
c
l
e
 
w
o
r
k
,
 
s
o
 
t
h
i
s
 
o
b
s
e
r
v
e
s
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
e
x
a
c
t
 
s
t
a
t
e
 
c
o
v
e
r
e
d
 
b
y
 
t
h
e
 
r
e
t
u
r
n
e
d
 
f
r
a
m
e
 
h
a
s
h
.
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
t
i
c
k
_
r
e
s
u
l
t
.
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
i
n
k
)
 
=
 
s
t
a
t
e
.
d
i
a
g
.
p
a
r
i
t
y
_
d
i
g
e
s
t
_
s
i
n
k
.
a
s
_
m
u
t
(
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
i
g
e
s
t
 
=
 
s
i
m
.
p
a
r
i
t
y
_
d
i
g
e
s
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
t
 
E
r
r
(
e
r
r
o
r
)
 
=
 
s
i
n
k
.
w
r
i
t
e
(
&
d
i
g
e
s
t
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
f
a
i
l
i
n
g
 
d
i
a
g
n
o
s
t
i
c
 
m
u
s
t
 
n
e
v
e
r
 
t
a
k
e
 
t
h
e
 
g
a
m
e
 
d
o
w
n
 
w
i
t
h
 
i
t
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
e
r
r
o
r
!
(
"
p
a
r
i
t
y
 
d
i
g
e
s
t
 
w
r
i
t
e
 
f
a
i
l
e
d
,
 
d
i
s
a
b
l
i
n
g
 
c
a
p
t
u
r
e
:
 
{
e
r
r
o
r
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
d
i
a
g
.
p
a
r
i
t
y
_
d
i
g
e
s
t
_
s
i
n
k
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
c
e
n
s
u
s
_
t
i
c
k
 
=
 
t
i
c
k
_
r
e
s
u
l
t
.
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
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
t
i
c
k
_
r
e
s
u
l
t
.
t
i
c
k
)
;
 
 
 
 
 
 
 
 
 
 
 
 
d
r
a
i
n
e
d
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
u
t
p
u
t
s
 
=
 
f
r
a
m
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
u
t
p
u
t
s
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
M
a
r
k
 
t
h
e
 
l
o
c
a
l
 
o
w
n
e
r
'
s
 
f
o
g
 
v
i
e
w
 
p
r
e
p
a
r
e
d
;
 
r
e
n
d
e
r
 
d
i
r
t
y
-
g
a
t
e
s
 
o
n
 
i
t
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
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
.
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
1
0
:
 
s
i
m
 
o
w
n
s
 
t
h
e
 
w
r
i
t
e
;
 
t
h
e
 
a
p
p
 
o
n
l
y
 
n
a
m
e
s
 
t
h
e
 
o
w
n
e
r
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
o
w
n
e
r
)
 
=
 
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
_
f
o
r
_
f
o
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
s
i
m
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
 
=
=
 
1
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
i
n
f
o
!
(
"
F
o
g
 
v
i
e
w
 
p
r
e
p
a
r
e
d
 
f
o
r
 
l
o
c
a
l
 
o
w
n
e
r
:
 
'
{
}
'
"
,
 
o
w
n
e
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
p
r
e
p
a
r
e
_
f
o
g
_
v
i
e
w
_
f
o
r
(
o
w
n
e
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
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
 
e
v
e
n
t
 
a
r
r
a
y
 
i
s
 
t
h
e
 
l
o
c
a
l
 
c
l
i
e
n
t
'
s
 
(
R
a
d
a
r
C
l
a
s
s
)
.
 
A
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
m
a
t
c
h
 
w
i
t
h
o
u
t
 
a
 
m
i
n
i
m
a
p
 
r
e
n
d
e
r
e
r
 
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
l
i
e
n
t
,
 
s
o
 
n
o
t
h
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
i
s
 
a
d
m
i
t
t
e
d
 
a
n
d
 
t
h
e
 
r
a
d
a
r
-
g
a
t
e
d
 
E
V
A
 
l
i
n
e
s
 
s
t
a
y
 
s
i
l
e
n
t
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
a
d
a
r
_
f
r
a
m
e
 
=
 
s
i
m
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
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
_
s
e
l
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
l
l
o
w
_
s
e
l
e
c
t
i
o
n
_
w
r
i
t
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
t
a
r
g
e
t
i
n
g
_
m
o
d
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
f
r
a
m
e
_
s
o
u
n
d
_
e
v
e
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
e
s
o
u
r
c
e
s
.
r
u
l
e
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
_
n
a
m
e
.
a
s
_
d
e
r
e
f
(
)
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
o
u
n
d
_
e
v
e
n
t
s
_
d
e
l
i
v
e
r
e
d
 
<
=
 
f
r
a
m
e
_
s
o
u
n
d
_
e
v
e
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
f
r
a
m
e
 
d
e
l
i
v
e
r
e
d
 
m
o
r
e
 
s
o
u
n
d
 
f
a
c
t
s
 
t
h
a
n
 
i
t
 
p
r
o
d
u
c
e
d
"
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
i
n
i
m
a
p
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
m
i
n
i
m
a
p
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
a
d
m
i
t
_
r
a
d
a
r
 
=
 
|
r
e
q
u
e
s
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
r
a
d
a
r
:
:
R
a
d
a
r
E
v
e
n
t
R
e
q
u
e
s
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
i
n
i
m
a
p
.
a
s
_
m
u
t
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
m
i
n
i
m
a
p
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
i
n
i
m
a
p
.
a
d
m
i
t
_
r
a
d
a
r
_
e
v
e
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
,
 
r
a
d
a
r
_
f
r
a
m
e
,
 
S
o
m
e
(
&
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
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
 
a
c
c
e
s
s
i
b
i
l
i
t
y
 
t
e
x
t
:
 
c
o
l
l
e
c
t
 
t
h
e
 
E
V
A
 
r
o
w
s
 
o
n
l
y
 
w
h
e
n
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
o
p
t
i
o
n
 
i
s
 
o
n
.
 
A
 
d
i
s
a
b
l
e
d
 
s
w
i
t
c
h
 
p
a
s
s
e
s
 
N
o
n
e
,
 
s
o
 
t
h
e
 
d
i
s
p
a
t
c
h
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
n
e
v
e
r
 
b
u
i
l
d
s
 
a
 
f
a
c
t
 
a
n
d
 
n
o
 
r
u
l
e
s
/
C
S
F
 
l
o
o
k
u
p
 
f
o
l
l
o
w
s
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
v
a
_
t
e
x
t
_
m
e
s
s
a
g
e
s
 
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
 
q
u
i
e
t
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
a
u
d
i
o
.
q
u
i
e
t
;
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
s
o
u
n
d
_
d
i
s
p
a
t
c
h
:
:
d
i
s
p
a
t
c
h
_
s
i
m
_
s
o
u
n
d
_
e
v
e
n
t
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
_
s
o
u
n
d
_
e
v
e
n
t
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
s
k
i
p
(
s
o
u
n
d
_
e
v
e
n
t
s
_
d
e
l
i
v
e
r
e
d
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
s
a
m
e
 
r
u
l
e
s
 
a
s
 
t
h
e
 
f
r
a
m
e
 
b
o
u
n
d
a
r
y
'
s
,
 
f
o
r
 
t
h
e
 
f
a
c
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
a
t
 
a
r
r
i
v
e
d
 
a
f
t
e
r
 
t
h
a
t
 
b
o
u
n
d
a
r
y
'
s
 
l
a
s
t
 
p
a
s
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
e
v
e
n
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
!
(
d
e
f
e
r
_
v
e
r
d
i
c
t
_
t
o
_
c
l
i
p
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
m
a
t
c
h
e
s
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
n
t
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
S
o
u
n
d
E
v
e
n
t
:
:
M
a
t
c
h
O
u
t
c
o
m
e
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
q
u
i
e
t
.
a
d
m
i
t
(
e
v
e
n
t
,
 
r
a
d
a
r
_
f
r
a
m
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
e
s
o
u
r
c
e
s
.
r
u
l
e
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
_
n
a
m
e
.
a
s
_
d
e
r
e
f
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
a
d
m
i
t
_
r
a
d
a
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
a
u
d
i
o
.
s
o
u
n
d
_
e
v
e
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
t
a
i
l
e
d
_
e
v
a
_
t
e
x
t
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
&
m
u
t
 
e
v
a
_
t
e
x
t
_
m
e
s
s
a
g
e
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
r
a
m
e
 
o
r
d
e
r
:
 
t
h
e
 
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
l
y
 
d
e
l
i
v
e
r
e
d
 
p
r
e
f
i
x
 
p
r
e
c
e
d
e
s
 
t
h
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
f
r
a
m
e
-
t
a
i
l
 
s
u
f
f
i
x
.
 
B
o
t
h
 
p
a
s
s
e
s
 
f
o
l
l
o
w
 
t
h
e
 
s
a
m
e
 
v
o
i
c
e
 
g
a
t
e
s
.
 
 
 
 
 
 
 
 
 
 
 
 
h
u
d
_
m
e
s
s
a
g
e
s
.
e
x
t
e
n
d
(
p
r
e
f
i
x
_
e
v
a
_
t
e
x
t
.
d
r
a
i
n
(
.
.
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
h
u
d
_
m
e
s
s
a
g
e
s
.
e
x
t
e
n
d
(
e
v
a
_
t
e
x
t
_
m
e
s
s
a
g
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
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
_
s
e
l
e
c
t
i
o
n
:
:
h
i
d
e
_
p
l
a
c
e
m
e
n
t
_
a
n
i
m
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
h
i
d
d
e
n
_
s
u
p
e
r
_
a
n
i
m
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
_
s
e
l
e
c
t
i
o
n
:
:
c
h
r
o
n
o
_
w
a
r
p
_
s
e
l
e
c
t
e
d
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
t
a
r
g
e
t
i
n
g
_
m
o
d
e
.
a
s
_
r
e
f
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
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
_
n
a
m
e
.
a
s
_
d
e
r
e
f
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
a
u
d
i
o
.
s
o
u
n
d
_
e
v
e
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
c
l
i
e
n
t
 
w
r
i
t
e
s
 
a
 
d
e
f
e
r
r
e
d
 
f
r
a
m
e
 
r
e
c
o
r
d
e
d
,
 
i
n
 
o
r
d
e
r
,
 
n
o
w
 
t
h
a
t
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
w
o
r
l
d
 
i
s
 
n
o
 
l
o
n
g
e
r
 
b
o
r
r
o
w
e
d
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
d
e
f
e
r
r
e
d
)
 
=
 
d
e
f
e
r
r
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
d
e
f
e
r
r
e
d
.
a
p
p
l
y
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
m
b
a
t
_
l
i
g
h
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
m
m
i
t
_
f
r
a
m
e
(
d
r
a
i
n
e
d
_
c
o
m
b
a
t
_
l
i
g
h
t
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
d
i
s
p
a
t
c
h
:
:
r
e
c
o
n
c
i
l
e
_
s
e
l
e
c
t
i
o
n
_
o
r
d
e
r
_
a
f
t
e
r
_
s
i
m
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
d
r
a
i
n
e
d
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
u
t
p
u
t
s
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
/
/
 
A
u
t
h
o
r
e
d
 
T
e
a
m
/
t
r
i
g
g
e
r
 
F
o
c
u
s
 
a
n
d
 
l
o
c
k
 
e
f
f
e
c
t
s
 
p
r
e
c
e
d
e
 
T
a
c
t
i
c
a
l
A
I
 
i
n
 
t
h
i
s
 
L
o
g
i
c
 
v
i
s
i
t
.
 
 
 
 
 
 
 
 
/
/
 
C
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
e
r
e
 
r
e
s
o
l
v
e
d
 
b
y
 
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
 
b
e
f
o
r
e
 
i
t
s
 
f
i
n
a
l
 
h
a
s
h
.
 
 
 
 
 
 
 
 
a
p
p
l
y
_
t
r
i
g
g
e
r
_
e
f
f
e
c
t
s
(
s
t
a
t
e
,
 
&
t
r
i
g
g
e
r
_
e
f
f
e
c
t
s
)
;
 
 
 
 
 
 
 
 
/
/
 
S
c
r
o
l
l
_
M
a
p
 
(
0
x
4
A
9
8
4
0
 
-
>
 
0
x
6
D
8
5
3
0
)
 
a
c
c
u
m
u
l
a
t
e
s
 
m
o
u
s
e
 
r
e
q
u
e
s
t
s
;
 
 
 
 
 
 
 
 
/
/
 
T
a
c
t
i
c
a
l
_
_
A
I
 
c
o
m
m
i
t
s
/
c
l
a
m
p
s
 
t
h
e
m
 
a
t
 
0
x
6
D
2
6
F
9
.
.
0
x
6
D
2
7
7
0
,
 
b
e
f
o
r
e
 
 
 
 
 
 
 
 
/
/
 
f
o
l
l
o
w
'
s
 
S
e
t
V
i
e
w
 
(
0
x
5
5
B
6
F
3
)
 
o
v
e
r
w
r
i
t
e
s
 
b
o
t
h
 
r
e
q
u
e
s
t
e
d
/
c
u
r
r
e
n
t
 
v
i
e
w
.
 
 
 
 
 
 
 
 
/
/
 
A
p
p
l
y
i
n
g
 
h
e
r
e
 
a
l
s
o
 
u
s
e
s
 
a
n
y
 
L
o
c
a
l
S
i
z
e
 
c
h
a
n
g
e
s
 
f
r
o
m
 
t
h
i
s
 
f
r
a
m
e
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
f
r
a
m
e
)
 
=
 
c
a
m
e
r
a
_
l
o
g
i
c
_
f
r
a
m
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
a
d
v
a
n
c
e
_
c
a
m
e
r
a
_
a
i
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
o
u
s
e
_
s
c
r
o
l
l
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
(
0
.
0
,
 
0
.
0
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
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
r
e
q
u
e
s
t
)
 
=
 
m
o
u
s
e
_
s
c
r
o
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
c
o
m
m
i
t
_
c
a
m
e
r
a
_
s
c
r
o
l
l
(
s
t
a
t
e
,
 
r
e
q
u
e
s
t
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
N
a
t
i
v
e
 
d
r
i
v
e
s
 
t
h
e
 
f
o
l
l
o
w
 
c
a
m
e
r
a
 
f
r
o
m
 
t
h
e
 
t
a
i
l
 
o
f
 
 
 
 
 
 
 
 
/
/
 
L
o
g
i
c
C
l
a
s
s
_
_
P
e
r
T
i
c
k
U
p
d
a
t
e
 
0
x
0
0
5
5
B
6
B
8
,
 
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
 
o
b
j
e
c
t
 
h
a
s
 
u
p
d
a
t
e
d
,
 
 
 
 
 
 
 
 
/
/
 
s
o
 
t
h
e
 
v
i
e
w
 
l
a
n
d
s
 
o
n
 
t
h
i
s
 
t
i
c
k
'
s
 
p
o
s
i
t
i
o
n
 
r
a
t
h
e
r
 
t
h
a
n
 
t
h
e
 
l
a
s
t
 
o
n
e
'
s
.
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
u
p
d
a
t
e
_
f
o
l
l
o
w
_
c
a
m
e
r
a
(
s
t
a
t
e
,
 
&
d
r
a
i
n
e
d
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
u
t
p
u
t
s
)
;
 
 
 
 
 
 
 
 
/
/
 
R
e
n
d
e
r
i
n
g
 
i
s
 
r
e
b
u
i
l
t
 
f
r
o
m
 
l
i
f
e
c
y
c
l
e
 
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
 
f
r
a
m
e
.
 
R
e
p
l
a
y
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
a
p
p
-
o
w
n
e
d
 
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
s
 
i
n
 
n
a
t
i
v
e
 
e
m
i
s
s
i
o
n
 
o
r
d
e
r
 
f
o
r
 
s
t
a
t
e
 
t
h
a
t
 
h
a
s
 
a
 
 
 
 
 
 
 
 
/
/
 
d
i
r
e
c
t
 
a
t
t
a
c
h
m
e
n
t
 
o
r
 
r
e
t
a
i
n
e
d
 
a
u
d
i
o
 
h
a
n
d
l
e
.
 
 
 
 
 
 
 
 
l
e
t
 
l
o
c
a
l
_
h
o
u
s
e
 
=
 
p
r
e
f
e
r
r
e
d
_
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
_
n
a
m
e
(
s
t
a
t
e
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
o
w
n
e
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
)
?
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
&
o
w
n
e
r
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
/
/
 
H
o
u
s
e
4
F
8
B
0
8
.
.
4
F
8
B
2
B
:
 
t
h
i
s
 
f
r
a
m
e
'
s
 
H
o
u
s
e
 
r
u
n
g
 
i
s
 
t
h
e
 
n
a
t
i
v
e
 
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
 
p
l
a
c
e
m
e
n
t
_
a
r
m
e
d
 
=
 
s
t
a
t
e
.
a
r
m
e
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
t
y
p
e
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
(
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
r
t
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
s
i
d
e
b
a
r
_
g
a
d
g
e
t
s
:
:
e
x
i
t
_
s
e
l
l
_
m
o
d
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
b
u
i
l
d
i
n
g
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
s
i
d
e
b
a
r
_
g
a
d
g
e
t
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
t
.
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
c
a
l
_
h
o
u
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
l
a
c
e
m
e
n
t
_
a
r
m
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
a
r
e
s
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
r
u
l
e
s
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
a
r
e
s
)
;
 
 
 
 
 
 
 
 
f
o
r
 
o
u
t
p
u
t
 
i
n
 
d
r
a
i
n
e
d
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
u
t
p
u
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
c
u
r
s
o
r
_
c
l
e
a
r
)
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
d
e
b
a
r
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
p
p
l
y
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
u
t
p
u
t
(
&
o
u
t
p
u
t
,
 
l
o
c
a
l
_
h
o
u
s
e
,
 
a
r
e
s
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
p
u
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
p
p
l
y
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
u
t
p
u
t
(
&
c
u
r
s
o
r
_
c
l
e
a
r
,
 
l
o
c
a
l
_
h
o
u
s
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
p
u
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
p
p
l
y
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
u
t
p
u
t
(
&
o
u
t
p
u
t
,
 
l
o
c
a
l
_
h
o
u
s
e
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
u
p
d
a
t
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
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
(
s
t
a
t
e
,
 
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
C
e
n
t
r
e
:
:
C
u
r
s
o
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
m
a
t
c
h
 
o
u
t
p
u
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
O
p
t
i
o
n
s
R
e
q
u
e
s
t
e
d
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
A
p
p
:
:
e
n
t
e
r
_
i
n
_
g
a
m
e
_
m
e
n
u
_
s
t
a
t
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
i
:
:
p
a
u
s
e
_
m
e
n
u
:
:
I
n
G
a
m
e
M
e
n
u
S
t
a
t
e
:
:
M
e
n
u
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
L
a
t
e
n
c
y
F
u
d
g
e
C
h
a
n
g
e
d
 
{
 
v
a
l
u
e
,
 
.
.
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
e
s
s
i
o
n
.
s
e
t
_
l
a
t
e
n
c
y
_
f
u
d
g
e
(
v
a
l
u
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
P
l
a
n
n
i
n
g
N
o
d
e
D
e
l
e
t
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
o
d
e
_
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
e
x
t
_
n
o
d
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
p
l
a
n
n
i
n
g
.
n
o
d
e
_
d
e
l
e
t
e
d
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
o
d
e
_
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
S
o
m
e
(
o
w
n
e
r
)
 
=
=
 
l
o
c
a
l
_
h
o
u
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
e
x
t
_
n
o
d
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
P
l
a
n
n
i
n
g
A
p
p
e
n
d
R
e
f
u
s
e
d
 
{
 
o
w
n
e
r
,
 
m
e
s
s
a
g
e
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
p
l
a
n
n
i
n
g
_
m
o
d
e
:
:
a
p
p
e
n
d
_
o
u
t
p
u
t
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
o
w
n
e
r
)
 
=
=
 
l
o
c
a
l
_
h
o
u
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
e
s
s
a
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
P
l
a
n
n
i
n
g
F
r
a
m
e
P
a
s
s
Q
u
e
u
e
d
 
{
 
o
w
n
e
r
,
 
m
e
s
s
a
g
e
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
p
l
a
n
n
i
n
g
_
m
o
d
e
:
:
a
p
p
e
n
d
_
o
u
t
p
u
t
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
o
w
n
e
r
)
 
=
=
 
l
o
c
a
l
_
h
o
u
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
e
s
s
a
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
M
P
l
a
y
e
r
_
D
e
f
e
a
t
e
d
'
s
 
l
o
c
a
l
 
b
r
a
n
c
h
 
d
e
l
e
t
e
s
 
P
l
a
y
e
r
P
t
r
'
s
 
b
e
a
c
o
n
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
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
o
m
m
a
n
d
 
b
a
r
 
a
n
d
 
l
e
a
v
e
s
 
b
e
a
c
o
n
 
m
o
d
e
 
(
0
x
0
0
4
F
C
1
C
6
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
0
x
0
0
4
F
C
1
D
9
,
 
0
x
0
0
4
F
C
1
F
A
)
,
 
t
h
e
n
 
s
e
t
s
 
t
h
e
 
c
h
a
t
 
m
a
s
k
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
(
0
x
0
0
4
F
C
2
3
E
)
 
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
i
n
e
 
(
0
x
0
0
4
F
C
2
7
1
)
 
t
h
i
s
 
f
r
a
m
e
 
p
o
s
t
s
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
n
y
 
d
e
f
e
a
t
 
t
h
a
t
 
e
n
d
s
 
t
h
e
 
m
a
t
c
h
 
r
e
o
p
e
n
s
 
t
h
e
 
b
a
r
 
(
0
x
0
0
4
F
C
5
9
1
)
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
M
u
l
t
i
p
l
a
y
e
r
H
o
u
s
e
D
e
f
e
a
t
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
a
t
c
h
_
d
e
c
i
d
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
S
o
m
e
(
o
w
n
e
r
)
 
=
=
 
l
o
c
a
l
_
h
o
u
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
b
e
a
c
o
n
s
:
:
l
o
c
a
l
_
p
l
a
y
e
r
_
d
e
f
e
a
t
e
d
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
d
e
b
a
r
_
g
a
d
g
e
t
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
l
o
s
e
_
c
o
m
m
a
n
d
_
b
a
r
_
a
t
_
l
o
c
a
l
_
d
e
f
e
a
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
.
c
h
a
t
.
l
o
c
a
l
_
p
l
a
y
e
r
_
d
e
f
e
a
t
e
d
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
d
e
b
a
r
_
g
a
d
g
e
t
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
o
p
e
n
_
c
o
m
m
a
n
d
_
b
a
r
_
a
t
_
m
a
t
c
h
_
e
n
d
(
m
a
t
c
h
_
d
e
c
i
d
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
S
i
d
e
b
a
r
C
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
O
p
t
i
o
n
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
S
i
d
e
b
a
r
R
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
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
P
r
o
d
u
c
t
i
o
n
B
e
g
i
n
A
t
t
e
m
p
t
e
d
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
P
r
o
d
u
c
t
i
o
n
F
a
c
t
o
r
y
L
i
n
k
e
d
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
P
r
o
d
u
c
t
i
o
n
B
u
i
l
d
i
n
g
R
e
a
d
y
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
P
r
o
d
u
c
t
i
o
n
F
a
c
t
o
r
y
A
b
a
n
d
o
n
i
n
g
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
P
r
o
d
u
c
t
i
o
n
F
a
c
t
o
r
y
U
n
l
i
n
k
e
d
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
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
P
l
a
c
e
m
e
n
t
R
e
t
r
y
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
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
P
l
a
c
e
m
e
n
t
S
u
c
c
e
e
d
e
d
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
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
P
r
o
d
u
c
t
i
o
n
A
b
a
n
d
o
n
e
d
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
C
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
Y
a
r
d
C
a
p
t
u
r
e
d
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
F
o
l
l
o
w
R
e
l
e
a
s
e
d
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
O
b
j
e
c
t
S
e
l
e
c
t
e
d
 
{
 
.
.
 
}
 
=
>
 
{
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
O
b
j
e
c
t
P
o
i
n
t
e
r
E
x
p
i
r
e
d
 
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
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
p
u
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
a
t
e
g
o
r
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
o
i
n
t
e
r
_
e
x
p
i
r
e
d
(
s
t
a
b
l
e
_
i
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
L
o
g
i
c
V
i
s
i
t
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
d
e
t
a
i
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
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
r
e
c
o
r
d
_
l
o
g
i
c
_
v
i
s
i
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
L
a
s
e
r
U
p
d
a
t
e
 
{
 
f
r
a
m
e
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
l
a
s
e
r
s
.
u
p
d
a
t
e
(
f
r
a
m
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
L
a
s
e
r
C
r
e
a
t
e
d
(
b
i
r
t
h
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
u
n
t
i
m
e
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
l
o
r
s
 
=
 
&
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
.
h
o
u
s
e
_
c
o
l
o
r
_
m
a
p
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
l
a
s
e
r
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
r
e
a
t
e
(
b
i
r
t
h
,
 
|
o
w
n
e
r
|
 
h
o
u
s
e
_
l
a
s
e
r
_
r
g
b
(
r
u
n
t
i
m
e
,
 
c
o
l
o
r
s
,
 
o
w
n
e
r
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
E
l
e
c
t
r
i
c
B
o
l
t
C
r
e
a
t
e
d
(
b
i
r
t
h
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
l
e
c
t
r
i
c
_
b
o
l
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
r
e
a
t
e
(
b
i
r
t
h
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
R
a
d
i
a
t
i
o
n
B
e
a
m
C
r
e
a
t
e
d
(
b
i
r
t
h
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
u
n
t
i
m
e
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
l
o
r
s
 
=
 
&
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
.
h
o
u
s
e
_
c
o
l
o
r
_
m
a
p
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
a
d
i
a
t
i
o
n
_
b
e
a
m
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
r
e
a
t
e
(
b
i
r
t
h
,
 
|
o
w
n
e
r
,
 
k
i
n
d
|
 
m
a
t
c
h
 
k
i
n
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
O
n
l
y
 
a
 
b
i
r
t
h
 
f
i
r
e
d
 
w
h
i
l
e
 
A
r
e
s
 
p
l
a
y
s
 
a
s
k
s
 
f
o
r
 
H
o
u
s
e
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
r
a
d
i
a
t
i
o
n
_
b
e
a
m
:
:
B
e
a
m
H
o
u
s
e
C
o
l
o
r
:
:
H
o
u
s
e
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
_
r
g
b
(
r
u
n
t
i
m
e
,
 
c
o
l
o
r
s
,
 
o
w
n
e
r
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
_
 
=
>
 
h
o
u
s
e
_
l
a
s
e
r
_
r
g
b
(
r
u
n
t
i
m
e
,
 
c
o
l
o
r
s
,
 
o
w
n
e
r
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
L
i
n
e
T
r
a
i
l
C
o
n
s
t
r
u
c
t
e
d
 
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
,
 
s
t
y
l
e
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
.
l
i
n
e
_
t
r
a
i
l
s
.
a
t
t
a
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
b
l
e
_
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
y
l
e
.
c
o
l
o
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
y
l
e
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
.
i
n
_
g
a
m
e
_
o
p
t
i
o
n
s
.
d
e
t
a
i
l
_
l
e
v
e
l
 
a
s
 
i
3
2
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
L
i
n
e
T
r
a
i
l
D
e
t
a
c
h
e
d
 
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
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
l
i
n
e
_
t
r
a
i
l
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
d
e
t
a
c
h
(
s
t
a
b
l
e
_
i
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
t
t
a
c
h
e
d
 
a
n
i
m
s
 
a
r
e
 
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
 
o
b
j
e
c
t
s
;
 
t
h
e
 
s
t
o
r
e
 
d
e
t
a
c
h
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
m
 
i
t
s
e
l
f
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
D
e
t
a
c
h
A
t
t
a
c
h
e
d
A
n
i
m
s
 
{
 
.
.
 
}
 
=
>
 
{
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
D
i
r
t
y
T
a
c
t
i
c
a
l
R
e
c
t
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
C
l
e
a
r
D
r
a
w
n
S
t
a
t
e
 
{
 
.
.
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
L
i
f
e
c
y
c
l
e
O
u
t
p
u
t
:
:
C
l
e
a
r
R
e
d
r
a
w
 
{
 
.
.
 
}
 
=
>
 
{
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
s
i
d
e
b
a
r
'
s
 
n
e
x
t
 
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
 
p
a
s
s
 
r
e
a
d
s
 
t
h
e
 
H
o
u
s
e
 
p
a
s
s
'
s
 
A
d
d
C
a
m
e
o
 
 
 
 
 
 
 
 
/
/
 
a
t
t
e
m
p
t
s
 
f
r
o
m
 
t
h
e
 
f
r
a
m
e
:
 
a
s
k
 
t
h
e
m
 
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
 
c
a
p
t
u
r
e
d
,
 
a
l
s
o
 
w
h
e
n
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
n
e
x
t
 
t
i
c
k
 
i
s
 
l
e
n
t
 
w
i
t
h
 
i
t
.
 
 
 
 
 
 
 
 
l
e
t
 
a
s
k
e
d
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
d
e
b
a
r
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
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
k
e
d
_
t
y
p
e
s
(
&
[
]
)
;
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
a
s
k
_
s
i
d
e
b
a
r
_
t
y
p
e
s
(
&
a
s
k
e
d
)
;
 
 
 
 
 
 
 
 
/
/
 
M
a
i
n
_
T
i
c
k
 
r
u
n
s
 
P
l
a
n
M
g
r
_
P
r
o
c
e
s
s
_
F
r
a
m
e
 
a
f
t
e
r
 
t
h
e
 
f
r
a
m
e
'
s
 
e
v
e
n
t
s
 
 
 
 
 
 
 
 
/
/
 
(
0
x
0
0
5
5
D
E
A
4
)
;
 
i
t
s
 
i
n
p
u
t
 
t
a
i
l
 
f
o
l
l
o
w
s
 
t
h
e
i
r
 
l
i
f
e
c
y
c
l
e
 
o
u
t
p
u
t
s
.
 
 
 
 
 
 
 
 
i
f
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
p
l
a
n
n
i
n
g
_
m
o
d
e
:
:
f
r
a
m
e
_
p
a
s
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
 
f
e
r
r
y
:
 
t
h
e
 
r
o
u
t
e
s
'
 
o
r
d
e
r
s
,
 
a
s
 
o
r
d
i
n
a
r
y
 
i
n
p
u
t
 
f
o
r
 
a
 
l
a
t
e
r
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
f
r
a
m
e
.
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
f
e
r
r
y
:
:
f
r
a
m
e
_
p
a
s
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
 
A
u
t
o
 
R
e
p
a
i
r
:
 
R
e
p
a
i
r
 
o
r
d
e
r
s
 
f
o
r
 
d
a
m
a
g
e
d
 
b
u
i
l
d
i
n
g
s
,
 
t
h
e
 
s
a
m
e
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
w
a
y
.
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
a
u
t
o
_
r
e
p
a
i
r
:
:
f
r
a
m
e
_
p
a
s
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
V
E
R
A
 
p
r
i
m
a
r
y
 
r
o
t
a
t
i
o
n
:
 
t
h
e
 
f
a
c
t
o
r
y
 
g
r
o
u
p
s
'
 
t
u
r
n
s
.
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
p
r
i
m
a
r
y
_
r
o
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
p
a
s
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
B
l
a
c
k
-
c
e
l
l
 
c
e
n
s
u
s
,
 
o
n
 
a
 
s
c
h
e
d
u
l
e
 
r
a
t
h
e
r
 
t
h
a
n
 
a
 
k
e
y
p
r
e
s
s
:
 
n
o
b
o
d
y
 
h
i
t
s
 
a
 
d
e
b
u
g
 
k
e
y
 
 
 
 
 
 
 
 
/
/
 
a
t
 
t
h
e
 
e
x
a
c
t
 
m
o
m
e
n
t
 
t
h
e
y
 
n
o
t
i
c
e
 
t
h
e
 
a
r
t
i
f
a
c
t
.
 
S
p
r
e
a
d
-
o
u
t
 
t
i
c
k
s
 
g
i
v
e
 
a
 
t
i
m
e
 
s
e
r
i
e
s
,
 
 
 
 
 
 
 
 
/
/
 
w
h
i
c
h
 
s
e
p
a
r
a
t
e
s
 
"
s
t
i
l
l
 
e
x
p
l
o
r
i
n
g
"
 
f
r
o
m
 
"
t
h
e
s
e
 
c
e
l
l
s
 
w
i
l
l
 
n
e
v
e
r
 
b
e
 
r
e
v
e
a
l
e
d
"
 
—
 
a
 
 
 
 
 
 
 
 
/
/
 
s
h
r
i
n
k
i
n
g
 
c
o
u
n
t
 
i
s
 
n
o
r
m
a
l
,
 
a
 
c
o
u
n
t
 
t
h
a
t
 
p
l
a
t
e
a
u
s
 
w
i
t
h
 
a
 
s
t
u
b
b
o
r
n
 
r
e
m
a
i
n
d
e
r
 
i
s
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
b
u
g
.
 
R
u
n
s
 
a
f
t
e
r
 
t
h
e
 
s
i
m
 
b
o
r
r
o
w
 
e
n
d
s
 
s
o
 
i
t
 
c
a
n
 
r
e
a
d
 
t
h
e
 
a
t
l
a
s
 
a
n
d
 
t
e
r
r
a
i
n
 
g
r
i
d
.
 
 
 
 
 
 
 
 
/
/
 
E
a
r
l
y
 
s
a
m
p
l
e
,
 
t
h
e
n
 
o
n
c
e
 
a
 
m
i
n
u
t
e
 
f
o
r
 
a
s
 
l
o
n
g
 
a
s
 
t
h
e
 
m
a
t
c
h
 
r
u
n
s
.
 
A
 
f
i
x
e
d
 
s
e
t
 
o
f
 
 
 
 
 
 
 
 
/
/
 
e
a
r
l
y
 
t
i
c
k
s
 
m
i
s
s
e
d
 
t
h
e
 
s
y
m
p
t
o
m
 
e
n
t
i
r
e
l
y
:
 
t
h
e
 
i
n
t
e
r
e
s
t
i
n
g
 
s
t
a
t
e
 
i
s
 
a
 
m
o
s
t
l
y
-
e
x
p
l
o
r
e
d
 
 
 
 
 
 
 
 
/
/
 
m
a
p
 
w
i
t
h
 
h
o
l
e
s
 
l
e
f
t
 
i
n
 
i
t
,
 
w
h
i
c
h
 
o
n
l
y
 
a
p
p
e
a
r
s
 
w
e
l
l
 
i
n
t
o
 
a
 
s
e
s
s
i
o
n
.
 
 
 
 
 
 
 
 
i
f
 
c
e
n
s
u
s
_
t
i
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
_
a
n
d
(
|
t
i
c
k
|
 
t
i
c
k
 
=
=
 
1
5
0
 
|
|
 
(
t
i
c
k
 
>
 
1
5
0
 
&
&
 
t
i
c
k
 
%
 
9
0
0
 
=
=
 
0
)
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
d
i
s
p
a
t
c
h
:
:
r
e
p
o
r
t
_
b
l
a
c
k
_
c
e
l
l
_
c
a
u
s
e
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
m
e
s
s
a
g
e
 
i
n
 
h
u
d
_
m
e
s
s
a
g
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
m
e
s
s
a
g
e
s
:
:
p
o
s
t
_
h
u
d
_
m
e
s
s
a
g
e
(
s
t
a
t
e
,
 
m
e
s
s
a
g
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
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
 
h
a
s
 
a
l
r
e
a
d
y
 
f
i
n
a
l
i
z
e
d
 
i
d
e
n
t
i
t
y
,
 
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
,
 
 
 
 
 
 
 
 
/
/
 
a
n
d
 
t
h
e
 
r
e
t
u
r
n
e
d
 
h
a
s
h
.
 
T
h
e
 
a
p
p
 
o
n
l
y
 
u
p
d
a
t
e
s
 
i
t
s
 
r
e
n
d
e
r
-
s
i
d
e
 
l
i
s
t
.
 
 
 
 
 
 
 
 
/
/
 
R
e
m
o
v
a
l
s
 
f
i
r
s
t
:
 
a
 
c
e
l
l
 
c
a
n
 
b
e
 
e
r
a
s
e
d
 
a
n
d
 
r
e
-
m
a
r
k
e
d
 
i
n
 
o
n
e
 
f
r
a
m
e
,
 
a
n
d
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
u
p
s
e
r
t
 
m
u
s
t
 
w
i
n
.
 
 
 
 
 
 
 
 
i
f
 
!
f
r
a
m
e
_
o
v
e
r
l
a
y
_
r
e
m
o
v
a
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
r
o
p
p
e
d
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
v
e
r
l
a
y
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
m
o
v
e
_
c
e
l
l
s
(
&
f
r
a
m
e
_
o
v
e
r
l
a
y
_
r
e
m
o
v
a
l
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
d
r
o
p
p
e
d
 
!
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
:
:
t
r
a
c
e
!
(
"
D
r
o
p
p
e
d
 
{
d
r
o
p
p
e
d
}
 
e
r
a
s
e
d
 
o
v
e
r
l
a
y
 
c
e
l
l
s
 
f
r
o
m
 
s
t
a
t
e
.
o
v
e
r
l
a
y
s
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
i
f
 
!
f
r
a
m
e
_
o
v
e
r
l
a
y
_
u
p
d
a
t
e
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
u
p
s
e
r
t
_
o
c
c
u
p
i
e
d
_
o
v
e
r
l
a
y
_
r
e
n
d
e
r
_
e
n
t
r
i
e
s
(
s
t
a
t
e
,
 
f
r
a
m
e
_
o
v
e
r
l
a
y
_
u
p
d
a
t
e
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
 
V
E
R
A
 
r
e
l
a
t
i
o
n
 
c
o
l
o
u
r
s
 
f
o
l
l
o
w
 
t
h
e
 
f
r
a
m
e
'
s
 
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
 
a
n
 
a
l
l
i
a
n
c
e
 
m
a
d
e
 
o
r
 
 
 
 
/
/
 
b
r
o
k
e
n
 
r
e
c
o
l
o
u
r
s
 
t
h
a
t
 
h
o
u
s
e
 
b
e
f
o
r
e
 
t
h
e
 
a
t
l
a
s
 
c
h
e
c
k
 
b
e
l
o
w
.
 
 
 
 
i
f
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
 
&
&
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
r
e
l
a
t
i
o
n
_
c
o
l
o
r
s
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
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
l
a
t
i
o
n
_
c
o
l
o
r
s
(
)
;
 
 
 
 
}
 
 
 
 
/
/
 
T
h
e
 
a
t
l
a
s
e
s
 
a
r
e
 
c
h
e
c
k
e
d
 
a
g
a
i
n
s
t
 
w
h
a
t
 
t
h
e
 
t
i
c
k
 
c
h
a
n
g
e
d
,
 
b
e
f
o
r
e
 
i
t
s
 
f
i
r
s
t
 
 
 
 
/
/
 
d
r
a
w
:
 
a
 
n
e
w
 
o
b
j
e
c
t
,
 
o
w
n
e
r
,
 
t
y
p
e
 
o
r
 
d
i
s
g
u
i
s
e
,
 
a
n
 
a
n
i
m
'
s
 
n
e
w
 
c
o
l
o
u
r
 
r
e
m
a
p
 
 
 
 
/
/
 
(
U
n
i
t
 
d
e
p
l
o
y
 
A
n
i
m
+
D
4
,
 
7
3
9
C
1
A
/
7
3
9
D
F
E
,
 
i
n
s
t
a
l
l
s
 
o
n
e
 
a
f
t
e
r
 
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
)
,
 
 
 
 
/
/
 
a
 
n
e
w
 
F
o
g
g
e
d
O
b
j
e
c
t
 
r
e
c
o
r
d
.
 
A
 
m
i
s
s
,
 
o
r
 
a
 
r
e
f
r
e
s
h
 
a
s
k
e
d
 
b
e
s
i
d
e
 
a
 
l
e
n
t
 
 
 
 
/
/
 
t
i
c
k
 
(
`
r
e
f
r
e
s
h
_
e
n
t
i
t
y
_
a
t
l
a
s
e
s
`
)
,
 
r
u
n
s
 
t
h
e
 
f
u
l
l
 
r
e
f
r
e
s
h
 
h
e
r
e
.
 
 
 
 
i
f
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
a
t
l
a
s
_
r
e
f
r
e
s
h
_
o
w
e
d
 
|
|
 
a
t
l
a
s
_
c
h
e
c
k
_
f
i
n
d
s
_
m
i
s
s
(
s
t
a
t
e
)
 
{
 
 
 
 
 
 
 
 
r
e
f
r
e
s
h
_
e
n
t
i
t
y
_
a
t
l
a
s
e
s
(
s
t
a
t
e
)
;
 
 
 
 
}
 
 
 
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
}
/
/
/
 
C
h
e
c
k
 
t
h
e
 
e
n
t
i
t
y
 
a
t
l
a
s
e
s
 
a
g
a
i
n
s
t
 
t
h
e
 
l
o
o
k
s
 
c
h
a
n
g
e
d
 
s
i
n
c
e
 
t
h
e
 
l
a
s
t
 
c
h
e
c
k
/
/
/
 
(
[
`
E
n
t
i
t
y
A
t
l
a
s
C
h
e
c
k
`
]
)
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
y
 
m
a
y
 
l
a
c
k
 
s
o
m
e
t
h
i
n
g
 
t
h
e
 
w
o
r
l
d
 
d
r
a
w
s
.
/
/
/
 
A
 
w
o
r
l
d
 
a
w
a
y
 
o
n
 
t
h
e
 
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
 
t
h
r
e
a
d
 
i
s
 
c
h
e
c
k
e
d
 
o
n
c
e
 
i
t
 
i
s
 
b
a
c
k
.
/
/
/
/
/
/
 
[
`
E
n
t
i
t
y
A
t
l
a
s
C
h
e
c
k
`
]
:
 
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
e
n
t
i
t
y
_
a
t
l
a
s
_
g
r
o
w
t
h
:
:
E
n
t
i
t
y
A
t
l
a
s
C
h
e
c
k
f
n
 
a
t
l
a
s
_
c
h
e
c
k
_
f
i
n
d
s
_
m
i
s
s
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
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
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
i
s
_
l
e
n
t
(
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
 
 
 
 
l
e
t
 
S
o
m
e
(
r
u
n
t
i
m
e
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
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
 
 
 
 
l
e
t
 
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
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
;
 
 
 
 
l
e
t
 
h
o
u
s
e
_
c
o
l
o
r
s
 
=
 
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
 
 
 
 
 
 
 
 
.
r
e
l
a
t
i
o
n
_
c
o
l
o
r
_
m
a
p
 
 
 
 
 
 
 
 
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
.
h
o
u
s
e
_
c
o
l
o
r
_
m
a
p
)
;
 
 
 
 
l
e
t
 
m
i
s
s
 
=
 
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
.
a
t
l
a
s
_
c
h
e
c
k
.
f
i
n
d
s
_
m
i
s
s
(
 
 
 
 
 
 
 
 
&
r
u
n
t
i
m
e
.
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
,
 
 
 
 
 
 
 
 
S
o
m
e
(
&
r
u
n
t
i
m
e
.
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
)
,
 
 
 
 
 
 
 
 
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
.
s
p
r
i
t
e
_
a
t
l
a
s
.
a
s
_
r
e
f
(
)
,
 
 
 
 
 
 
 
 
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
.
u
n
i
t
_
a
t
l
a
s
.
a
s
_
r
e
f
(
)
,
 
 
 
 
 
 
 
 
h
o
u
s
e
_
c
o
l
o
r
s
,
 
 
 
 
)
;
 
 
 
 
i
f
 
!
m
i
s
s
 
{
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
.
a
t
l
a
s
_
c
h
e
c
k
 
 
 
 
 
 
 
 
 
 
 
 
.
c
h
e
c
k
e
d
(
&
r
u
n
t
i
m
e
.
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
,
 
h
o
u
s
e
_
c
o
l
o
r
s
)
;
 
 
 
 
}
 
 
 
 
m
i
s
s
}
/
/
/
 
T
h
e
 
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
-
o
w
n
e
d
 
l
i
g
h
t
 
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
'
s
 
p
a
s
s
 
w
o
r
k
/
/
/
 
(
[
`
M
a
t
c
h
L
i
g
h
t
i
n
g
:
:
a
f
t
e
r
_
p
a
s
s
`
]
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
l
i
g
h
t
i
n
g
:
:
M
a
t
c
h
L
i
g
h
t
i
n
g
:
:
a
f
t
e
r
_
p
a
s
s
)
)
.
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
c
e
l
l
_
l
i
g
h
t
i
n
g
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
l
e
t
 
S
o
m
e
(
r
u
n
t
i
m
e
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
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
u
n
t
i
m
e
.
r
e
s
o
u
r
c
e
s
.
t
e
r
r
a
i
n
_
t
e
m
p
l
a
t
e
.
a
s
_
r
e
f
(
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
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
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
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
;
 
 
 
 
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
.
l
i
g
h
t
i
n
g
.
a
f
t
e
r
_
p
a
s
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
 
 
 
 
 
 
 
 
&
r
u
n
t
i
m
e
.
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
,
 
 
 
 
 
 
 
 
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
.
i
n
_
g
a
m
e
_
o
p
t
i
o
n
s
.
d
e
t
a
i
l
_
l
e
v
e
l
,
 
 
 
 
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
 
a
p
p
l
y
_
t
r
i
g
g
e
r
_
e
f
f
e
c
t
s
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
e
f
f
e
c
t
s
:
 
&
[
T
r
i
g
g
e
r
E
f
f
e
c
t
]
)
 
{
 
 
 
 
l
e
t
 
m
u
t
 
r
e
f
r
e
s
h
_
s
i
d
e
b
a
r
 
=
 
f
a
l
s
e
;
 
 
 
 
f
o
r
 
e
f
f
e
c
t
 
i
n
 
e
f
f
e
c
t
s
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
e
f
f
e
c
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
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
P
a
u
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
u
r
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
e
r
m
o
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
o
w
 
=
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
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
p
a
u
s
e
:
:
e
n
t
e
r
(
s
t
a
t
e
,
 
*
d
u
r
a
t
i
o
n
,
 
*
o
u
t
e
r
m
o
s
t
,
 
n
o
w
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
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
R
e
s
u
m
e
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
o
w
 
=
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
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
p
a
u
s
e
:
:
r
e
s
u
m
e
(
s
t
a
t
e
,
 
n
o
w
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
T
a
l
k
B
u
b
b
l
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
c
t
o
r
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
a
l
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
u
r
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
o
w
 
=
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
a
l
k
_
b
u
b
b
l
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
(
*
a
c
t
o
r
,
 
*
v
a
l
u
e
,
 
*
d
u
r
a
t
i
o
n
,
 
n
o
w
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
M
u
s
i
c
T
h
e
m
e
 
{
 
r
e
q
u
e
s
t
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
w
a
l
l
_
m
s
 
=
 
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
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
f
r
a
m
e
_
p
a
c
e
r
:
:
w
a
l
l
_
c
l
o
c
k
_
m
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
a
u
d
i
o
.
q
u
e
u
e
_
t
h
e
m
e
(
r
e
q
u
e
s
t
,
 
w
a
l
l
_
m
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
C
h
r
o
n
o
S
c
r
e
e
n
 
{
 
c
o
m
m
a
n
d
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
c
h
r
o
n
o
_
s
c
r
e
e
n
:
:
a
p
p
l
y
(
s
t
a
t
e
,
 
*
c
o
m
m
a
n
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
R
a
d
a
r
M
o
v
i
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
d
e
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
u
s
e
_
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
,
 
 
 
 
 
 
 
 
 
 
 
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
!
(
*
p
a
u
s
e
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
u
p
e
r
:
:
n
a
r
r
a
t
i
v
e
_
s
y
n
c
:
:
q
u
e
u
e
(
s
t
a
t
e
,
 
s
u
p
e
r
:
:
n
a
r
r
a
t
i
v
e
_
s
y
n
c
:
:
C
l
i
p
:
:
R
a
d
a
r
(
*
i
n
d
e
x
)
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
r
a
d
a
r
_
m
o
v
i
e
:
:
e
n
q
u
e
u
e
(
s
t
a
t
e
,
 
*
i
n
d
e
x
,
 
*
p
a
u
s
e
_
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
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
F
u
l
l
s
c
r
e
e
n
M
o
v
i
e
 
{
 
i
n
d
e
x
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
s
u
p
e
r
:
:
n
a
r
r
a
t
i
v
e
_
s
y
n
c
:
:
q
u
e
u
e
(
s
t
a
t
e
,
 
s
u
p
e
r
:
:
n
a
r
r
a
t
i
v
e
_
s
y
n
c
:
:
C
l
i
p
:
:
F
u
l
l
s
c
r
e
e
n
(
*
i
n
d
e
x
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
a
m
e
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
t
i
v
e
_
r
u
l
e
s
(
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
r
u
l
e
s
|
 
r
u
l
e
s
.
m
o
v
i
e
s
(
)
.
n
a
m
e
(
*
i
n
d
e
x
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
s
t
r
:
:
t
o
_
o
w
n
e
d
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
n
a
m
e
)
 
=
 
n
a
m
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
A
p
p
:
:
s
t
a
r
t
_
f
u
l
l
s
c
r
e
e
n
_
m
o
v
i
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
n
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
f
r
o
n
t
e
n
d
:
:
f
u
l
l
s
c
r
e
e
n
_
m
o
v
i
e
:
:
M
o
v
i
e
R
e
t
u
r
n
:
:
R
u
n
n
i
n
g
S
c
e
n
a
r
i
o
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
C
o
n
s
u
m
e
d
 
b
y
 
t
h
e
 
f
r
a
m
e
'
s
 
e
x
i
s
t
i
n
g
 
b
r
i
d
g
e
/
t
e
r
r
a
i
n
 
r
e
f
r
e
s
h
.
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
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
t
e
C
h
a
n
g
e
d
 
=
>
 
{
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
E
v
a
V
o
i
c
e
 
{
 
i
n
d
e
x
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
f
x
)
,
 
S
o
m
e
(
c
a
t
a
l
o
g
)
)
 
=
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
a
u
d
i
o
.
s
f
x
_
p
l
a
y
e
r
.
a
s
_
m
u
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
a
u
d
i
o
_
c
a
t
a
l
o
g
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
f
x
.
s
e
t
_
t
r
i
g
g
e
r
_
e
v
a
_
v
o
i
c
e
(
*
i
n
d
e
x
,
 
c
a
t
a
l
o
g
.
e
v
a
(
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
H
o
m
e
C
a
m
e
r
a
 
{
 
c
o
o
r
d
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
a
p
p
l
y
_
h
o
m
e
_
c
a
m
e
r
a
(
s
t
a
t
e
,
 
*
c
o
o
r
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
C
a
m
e
r
a
A
t
C
o
o
r
d
 
{
 
c
o
o
r
d
,
 
v
e
l
o
c
i
t
y
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
a
p
p
l
y
_
t
r
i
g
g
e
r
_
c
a
m
e
r
a
(
s
t
a
t
e
,
 
*
c
o
o
r
d
,
 
*
v
e
l
o
c
i
t
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
I
n
p
u
t
L
o
c
k
C
h
a
n
g
e
d
 
{
 
l
o
c
k
e
d
,
 
w
a
s
_
l
o
c
k
e
d
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
p
a
i
g
n
_
i
n
p
u
t
:
:
a
p
p
l
y
_
l
o
c
k
_
e
f
f
e
c
t
(
s
t
a
t
e
,
 
*
l
o
c
k
e
d
,
 
*
w
a
s
_
l
o
c
k
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
C
a
n
c
e
l
P
l
a
c
e
m
e
n
t
M
o
d
e
s
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
M
a
i
n
_
T
i
c
k
 
r
u
n
s
 
L
o
g
i
c
,
 
w
h
e
r
e
 
a
c
t
i
o
n
 
4
6
 
f
i
r
e
s
 
(
0
x
0
0
5
5
D
C
9
E
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
e
f
o
r
e
 
t
h
e
 
f
r
a
m
e
'
s
 
e
v
e
n
t
s
 
(
0
x
0
0
6
4
7
2
6
0
 
a
t
 
0
x
0
0
5
5
D
E
4
0
 
-
>
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
E
x
e
c
u
t
e
_
D
o
L
i
s
t
 
0
x
0
0
6
4
C
3
8
0
)
.
 
A
 
P
L
A
C
E
 
t
h
a
t
 
f
a
i
l
s
 
i
n
 
t
h
a
t
 
f
r
a
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
s
t
o
r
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
m
e
n
t
 
(
H
o
u
s
e
P
l
a
c
e
 
0
x
0
0
4
F
B
3
9
5
.
.
0
x
0
0
4
F
B
4
9
A
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
f
t
e
r
 
t
h
i
s
 
c
l
e
a
r
;
 
t
h
e
 
B
u
i
l
d
i
n
g
P
l
a
c
e
m
e
n
t
R
e
t
r
y
 
o
u
t
p
u
t
s
,
 
a
p
p
l
i
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
f
t
e
r
 
t
h
e
s
e
 
e
f
f
e
c
t
s
,
 
k
e
e
p
 
t
h
a
t
 
o
r
d
e
r
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
p
a
i
g
n
_
i
n
p
u
t
:
:
c
a
n
c
e
l
_
p
l
a
c
e
m
e
n
t
_
m
o
d
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
s
i
d
e
b
a
r
_
g
a
d
g
e
t
_
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
R
e
c
e
n
t
E
v
e
n
t
C
e
l
l
 
{
 
c
e
l
l
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
i
n
i
m
a
p
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
m
i
n
i
m
a
p
.
a
s
_
m
u
t
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
m
i
n
i
m
a
p
.
r
e
m
e
m
b
e
r
_
e
v
e
n
t
_
c
e
l
l
(
*
c
e
l
l
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
L
o
c
a
l
i
z
e
d
M
e
s
s
a
g
e
 
{
 
c
s
f
_
l
a
b
e
l
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
m
e
s
s
a
g
e
s
:
:
p
o
s
t
_
t
r
i
g
g
e
r
_
m
e
s
s
a
g
e
(
s
t
a
t
e
,
 
c
s
f
_
l
a
b
e
l
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
S
e
l
e
c
t
S
i
d
e
b
a
r
T
a
b
 
{
 
i
n
d
e
x
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
f
r
e
s
h
_
s
i
d
e
b
a
r
 
=
 
t
r
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
t
a
b
)
 
=
 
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
.
s
i
d
e
b
a
r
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
.
s
e
l
e
c
t
a
b
l
e
_
t
a
b
(
*
i
n
d
e
x
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
r
i
g
g
e
r
6
E
4
1
0
0
 
b
y
p
a
s
s
e
s
 
t
h
e
 
p
l
a
y
e
r
-
i
n
p
u
t
 
l
o
c
k
,
 
r
e
t
a
i
n
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
e
a
c
h
 
s
t
r
i
p
'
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
 
s
c
r
o
l
l
 
s
t
a
t
e
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
.
a
c
t
i
v
e
_
s
i
d
e
b
a
r
_
t
a
b
 
=
 
t
a
b
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
T
r
i
g
g
e
r
E
f
f
e
c
t
:
:
F
l
a
s
h
S
i
d
e
b
a
r
C
a
m
e
o
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
a
t
e
g
o
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
i
n
d
e
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
u
r
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
f
r
e
s
h
_
s
i
d
e
b
a
r
 
=
 
t
r
u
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
r
u
n
t
i
m
e
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
d
e
b
a
r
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
l
a
s
h
_
c
a
m
e
o
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
*
c
a
t
e
g
o
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
*
t
y
p
e
_
i
n
d
e
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
*
d
u
r
a
t
i
o
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
*
f
r
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
t
i
m
e
.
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
u
n
t
i
m
e
.
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
 
P
u
b
l
i
s
h
 
t
h
e
 
t
a
b
 
a
n
d
 
i
n
i
t
i
a
l
 
f
l
a
s
h
 
p
h
a
s
e
 
i
n
 
t
h
i
s
 
s
a
m
e
 
o
r
d
e
r
e
d
 
b
a
t
c
h
;
 
 
 
 
/
/
 
i
n
p
u
t
 
e
v
e
n
t
s
 
a
r
e
 
n
o
t
 
r
e
q
u
i
r
e
d
 
t
o
 
e
x
p
o
s
e
 
t
r
i
g
g
e
r
-
a
u
t
h
o
r
e
d
 
U
I
 
c
h
a
n
g
e
s
.
 
 
 
 
i
f
 
r
e
f
r
e
s
h
_
s
i
d
e
b
a
r
 
{
 
 
 
 
 
 
 
 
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
s
i
d
e
b
a
r
_
r
e
n
d
e
r
:
:
r
e
f
r
e
s
h
_
s
i
d
e
b
a
r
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
s
t
a
t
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
e
r
e
 
`
D
i
s
p
l
a
y
C
l
a
s
s
:
:
U
p
d
a
t
e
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
C
e
n
t
e
r
 
@
 
0
x
0
0
4
A
9
1
B
0
`
 
t
a
k
e
s
 
a
n
 
a
r
m
e
d
/
/
/
 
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
o
u
n
d
a
t
i
o
n
 
c
e
n
t
r
e
 
f
r
o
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
 
e
n
u
m
 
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
C
e
n
t
r
e
 
{
 
 
 
 
/
/
/
 
T
h
e
 
C
e
l
l
 
u
n
d
e
r
 
t
h
e
 
c
u
r
s
o
r
 
w
h
e
r
e
v
e
r
 
i
t
 
i
s
.
 
T
h
e
 
H
o
m
e
 
v
i
e
w
 
 
 
 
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
3
1
8
1
A
`
)
,
 
t
h
e
 
f
o
u
r
 
v
i
e
w
 
b
o
o
k
m
a
r
k
s
 
(
`
0
x
0
0
5
3
7
3
C
3
`
,
 
`
0
x
0
0
5
3
7
4
B
3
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
5
3
7
5
A
3
`
,
 
`
0
x
0
0
5
3
7
6
9
3
`
)
 
a
n
d
 
t
h
e
 
r
a
d
a
r
 
e
v
e
n
t
 
j
u
m
p
 
(
`
0
x
0
0
7
3
4
2
0
0
`
)
 
 
 
 
/
/
/
 
p
a
s
s
 
t
h
e
 
n
u
l
l
 
c
e
n
t
r
e
,
 
w
h
i
c
h
 
m
e
a
n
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
A
9
1
E
2
.
.
0
x
0
0
4
A
9
2
B
1
`
)
;
 
a
 
 
 
 
/
/
/
 
p
l
a
c
e
m
e
n
t
 
r
e
t
r
y
 
p
a
s
s
e
s
 
t
h
e
 
c
u
r
s
o
r
'
s
 
`
P
r
o
c
e
s
s
C
l
i
c
k
C
o
o
r
d
s
`
 
C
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
F
B
3
F
8
.
.
0
x
0
0
4
F
B
4
8
4
`
)
.
 
 
 
 
C
u
r
s
o
r
,
 
 
 
 
/
/
/
 
T
h
e
 
t
a
c
t
i
c
a
l
 
g
a
d
g
e
t
'
s
 
c
a
l
l
 
e
a
c
h
 
f
r
a
m
e
 
(
`
D
i
s
p
l
a
y
C
l
a
s
s
:
:
A
c
t
i
o
n
 
@
 
 
 
 
/
/
/
 
0
x
0
0
4
A
A
C
1
0
`
,
 
a
t
 
`
0
x
0
0
4
A
A
D
0
4
`
)
,
 
w
h
i
c
h
 
o
n
l
y
 
t
h
e
 
b
a
t
t
l
e
f
i
e
l
d
'
s
 
r
e
g
i
o
n
 
 
 
 
/
/
/
 
r
e
a
c
h
e
s
:
 
o
f
f
 
i
t
,
 
o
v
e
r
 
t
h
e
 
s
i
d
e
b
a
r
 
o
r
 
t
h
e
 
r
a
d
a
r
,
 
t
h
e
 
c
e
n
t
r
e
 
s
t
a
y
s
.
 
 
 
 
T
a
c
t
i
c
a
l
,
 
 
 
 
/
/
/
 
A
 
g
i
v
e
n
 
C
e
l
l
:
 
p
l
a
c
e
m
e
n
t
 
s
t
a
r
t
'
s
 
f
a
c
t
o
r
y
 
C
e
l
l
 
 
 
 
/
/
/
 
(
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
B
e
g
i
n
_
B
u
i
l
d
i
n
g
_
P
l
a
c
e
m
e
n
t
 
@
 
0
x
0
0
4
F
B
8
4
0
`
,
 
a
t
 
`
0
x
0
0
4
F
B
8
F
E
`
)
.
 
 
 
 
C
e
l
l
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
}
i
m
p
l
 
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
C
e
n
t
r
e
 
{
 
 
 
 
/
/
/
 
T
h
e
 
c
e
n
t
r
e
 
C
e
l
l
 
t
h
i
s
 
c
a
l
l
 
t
a
k
e
s
,
 
o
r
 
`
N
o
n
e
`
 
w
h
e
r
e
 
t
h
e
 
l
a
t
c
h
e
d
 
c
e
n
t
r
e
 
 
 
 
/
/
/
 
(
`
h
a
s
_
c
e
n
t
r
e
`
)
 
s
t
a
y
s
;
 
`
c
u
r
s
o
r
`
 
a
n
s
w
e
r
s
 
t
h
e
 
C
e
l
l
 
u
n
d
e
r
 
t
h
e
 
c
u
r
s
o
r
.
 
 
 
 
f
n
 
c
e
l
l
(
 
 
 
 
 
 
 
 
s
e
l
f
,
 
 
 
 
 
 
 
 
h
a
s
_
c
e
n
t
r
e
:
 
b
o
o
l
,
 
 
 
 
 
 
 
 
o
v
e
r
_
b
a
t
t
l
e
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
 
 
 
 
 
 
 
 
c
u
r
s
o
r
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
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
T
a
c
t
i
c
a
l
 
i
f
 
h
a
s
_
c
e
n
t
r
e
 
&
&
 
!
o
v
e
r
_
b
a
t
t
l
e
f
i
e
l
d
 
=
>
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
C
u
r
s
o
r
 
|
 
S
e
l
f
:
:
T
a
c
t
i
c
a
l
 
=
>
 
S
o
m
e
(
c
u
r
s
o
r
(
)
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
R
e
-
c
e
n
t
r
e
 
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
 
(
[
`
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
C
e
n
t
r
e
`
]
)
 
t
h
r
o
u
g
h
 
i
t
s
 
l
a
t
c
h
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
a
p
p
:
:
i
n
p
u
t
:
:
s
t
a
t
e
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
L
a
t
c
h
`
]
)
 
a
n
d
 
r
e
f
r
e
s
h
 
t
h
e
 
a
r
m
e
d
/
/
/
 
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
 
p
r
e
v
i
e
w
 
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
c
r
a
t
e
)
 
f
n
 
u
p
d
a
t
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
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
c
e
n
t
r
e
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
C
e
n
t
r
e
)
 
{
 
 
 
 
l
e
t
 
c
u
r
s
o
r
_
c
e
l
l
 
=
 
|
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
|
 
{
 
 
 
 
 
 
 
 
s
c
r
e
e
n
_
p
o
i
n
t
_
t
o
_
w
o
r
l
d
_
c
e
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
u
r
s
o
r
_
x
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
u
r
s
o
r
_
y
,
 
 
 
 
 
 
 
 
)
 
 
 
 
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
t
y
p
e
_
i
d
)
 
=
 
s
t
a
t
e
.
a
r
m
e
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
t
y
p
e
(
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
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
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
w
o
r
l
d
 
c
o
p
y
 
b
e
s
i
d
e
 
a
 
l
e
n
t
 
t
i
c
k
 
h
a
s
 
n
o
 
C
e
l
l
 
h
e
i
g
h
t
s
 
t
o
 
p
i
c
k
 
w
i
t
h
.
 
 
 
 
 
 
 
 
i
f
 
!
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
i
s
_
l
e
n
t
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
c
e
l
l
)
 
=
 
c
e
n
t
r
e
.
c
e
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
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
_
l
a
t
c
h
.
o
r
i
g
i
n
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
c
u
r
s
o
r
_
o
v
e
r
_
b
a
t
t
l
e
f
i
e
l
d
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
c
u
r
s
o
r
_
c
e
l
l
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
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
_
l
a
t
c
h
.
f
o
l
l
o
w
(
c
e
l
l
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
}
;
 
 
 
 
i
f
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
i
n
p
u
t
 
 
 
 
 
 
 
 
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
p
l
a
c
e
m
e
n
t
_
i
s
s
u
e
r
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
 
 
 
 
{
 
 
 
 
 
 
 
 
/
/
 
P
r
o
d
u
c
t
-
o
n
l
y
 
p
o
i
n
t
e
r
 
e
x
p
i
r
y
 
r
e
t
a
i
n
s
 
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
 
t
y
p
e
/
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
 
 
 
 
 
 
 
 
/
/
 
i
t
 
i
s
 
n
e
i
t
h
e
r
 
a
n
 
a
b
a
n
d
o
n
 
n
o
r
 
a
 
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
 
t
o
 
e
m
i
t
 
a
n
o
t
h
e
r
 
P
L
A
C
E
.
 
 
 
 
 
 
 
 
/
/
 
R
E
S
I
D
U
A
L
:
 
`
0
x
0
0
4
A
9
1
B
0
`
 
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
+
0
x
1
1
7
C
)
,
 
n
o
t
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
p
r
o
d
u
c
t
 
(
+
0
x
1
1
A
4
)
,
 
s
o
 
n
a
t
i
v
e
l
y
 
t
h
e
 
g
r
i
d
 
k
e
e
p
s
 
f
o
l
l
o
w
i
n
g
 
t
h
e
 
c
u
r
s
o
r
 
 
 
 
 
 
 
 
/
/
 
a
f
t
e
r
 
t
h
e
 
p
r
o
d
u
c
t
 
e
x
p
i
r
e
s
;
 
h
e
r
e
 
i
t
 
s
t
a
y
s
 
w
h
e
r
e
 
i
t
 
w
a
s
.
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
}
 
 
 
 
/
/
 
T
h
e
 
o
w
n
e
r
'
s
 
b
u
i
l
d
i
n
g
s
 
b
o
u
n
d
 
t
h
e
 
b
u
i
l
d
 
a
r
e
a
 
(
`
i
s
_
w
i
t
h
i
n
_
b
u
i
l
d
_
a
r
e
a
`
)
,
 
 
 
 
/
/
 
a
n
d
 
t
h
e
 
w
o
r
l
d
 
c
o
p
y
 
b
e
s
i
d
e
 
a
 
l
e
n
t
 
t
i
c
k
 
h
a
s
 
n
o
 
o
b
j
e
c
t
s
:
 
t
h
e
 
p
r
e
v
i
e
w
 
 
 
 
/
/
 
a
n
s
w
e
r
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
 
t
i
c
k
 
l
e
f
t
 
s
t
a
n
d
s
 
u
n
t
i
l
 
i
t
 
i
s
 
b
a
c
k
.
 
 
 
 
i
f
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
i
s
_
l
e
n
t
(
)
 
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
 
o
w
n
e
r
 
=
 
p
r
e
f
e
r
r
e
d
_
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
(
s
t
a
t
e
)
;
 
 
 
 
l
e
t
 
(
S
o
m
e
(
o
w
n
e
r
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
)
,
 
S
o
m
e
(
r
u
l
e
s
)
)
 
=
 
(
 
 
 
 
 
 
 
 
o
w
n
e
r
,
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
m
_
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
r
t
|
 
&
r
t
.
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
)
,
 
 
 
 
 
 
 
 
s
t
a
t
e
.
r
u
l
e
s
(
)
,
 
 
 
 
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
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
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
(
f
w
,
 
f
h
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
_
s
t
r
)
 
=
 
r
u
l
e
s
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
(
t
y
p
e
_
i
d
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
o
b
j
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
w
,
 
h
)
 
=
 
o
b
j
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
.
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
)
;
 
 
 
 
 
 
 
 
 
 
 
 
(
w
,
 
h
,
 
o
b
j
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
.
c
l
o
n
e
(
)
)
 
 
 
 
 
 
 
 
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
(
(
1
,
 
1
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
)
;
 
 
 
 
/
/
 
L
o
g
 
a
t
 
i
n
f
o
 
l
e
v
e
l
 
o
n
c
e
 
p
e
r
 
t
y
p
e
_
i
d
 
c
h
a
n
g
e
 
s
o
 
i
t
'
s
 
v
i
s
i
b
l
e
 
i
n
 
c
o
n
s
o
l
e
.
 
 
 
 
/
/
 
P
r
o
c
e
s
s
-
w
i
d
e
,
 
l
i
k
e
 
t
h
e
 
l
o
g
 
i
t
 
t
h
r
o
t
t
l
e
s
.
 
 
 
 
s
t
a
t
i
c
 
L
A
S
T
_
L
O
G
:
 
s
t
d
:
:
s
y
n
c
:
:
a
t
o
m
i
c
:
:
A
t
o
m
i
c
U
6
4
 
=
 
s
t
d
:
:
s
y
n
c
:
:
a
t
o
m
i
c
:
:
A
t
o
m
i
c
U
6
4
:
:
n
e
w
(
0
)
;
 
 
 
 
l
e
t
 
h
a
s
h
:
 
u
6
4
 
=
 
t
y
p
e
_
i
d
 
 
 
 
 
 
 
 
.
a
s
_
b
y
t
e
s
(
)
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
.
f
o
l
d
(
0
u
6
4
,
 
|
a
c
c
,
 
&
b
|
 
a
c
c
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
3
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
a
d
d
(
b
 
a
s
 
u
6
4
)
)
;
 
 
 
 
i
f
 
L
A
S
T
_
L
O
G
.
s
w
a
p
(
h
a
s
h
,
 
s
t
d
:
:
s
y
n
c
:
:
a
t
o
m
i
c
:
:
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
R
e
l
a
x
e
d
)
 
!
=
 
h
a
s
h
 
{
 
 
 
 
 
 
 
 
l
o
g
:
:
i
n
f
o
!
(
 
 
 
 
 
 
 
 
 
 
 
 
"
P
l
a
c
e
m
e
n
t
 
p
r
e
v
i
e
w
:
 
t
y
p
e
=
{
}
 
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
\
"
{
}
\
"
 
→
 
{
}
x
{
}
"
,
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
_
i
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
_
s
t
r
,
 
 
 
 
 
 
 
 
 
 
 
 
f
w
,
 
 
 
 
 
 
 
 
 
 
 
 
f
h
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
m
u
t
 
l
a
t
c
h
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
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
_
l
a
t
c
h
;
 
 
 
 
/
/
 
U
p
d
a
t
e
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
C
e
n
t
e
r
4
A
9
1
B
0
 
t
a
k
e
s
 
t
h
e
 
c
u
r
s
o
r
'
s
 
C
e
l
l
 
f
r
o
m
 
 
 
 
/
/
 
`
R
a
d
a
r
C
l
a
s
s
:
:
C
l
i
c
k
_
C
e
l
l
_
C
a
l
c
 
@
 
0
x
0
0
6
5
3
7
6
0
`
 
(
`
0
x
0
0
4
A
9
2
5
1
`
)
:
 
t
h
e
 
 
 
 
/
/
 
t
a
c
t
i
c
a
l
 
S
c
r
e
e
n
P
i
x
e
l
T
o
C
e
l
l
 
a
n
s
w
e
r
 
t
h
i
s
 
s
h
a
r
e
d
 
i
n
v
e
r
s
e
 
p
o
r
t
s
.
 
 
 
 
/
/
 
U
p
d
a
t
e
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
C
e
n
t
e
r
4
A
9
1
B
0
 
u
s
e
s
 
c
e
n
t
e
r
 
+
 
t
h
e
 
t
y
p
e
'
s
 
a
c
t
i
v
e
 
o
f
f
s
e
t
.
 
 
 
 
/
/
 
R
e
s
o
l
v
e
 
i
t
 
b
e
f
o
r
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
/
g
r
o
u
n
d
/
s
h
r
o
u
d
,
 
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
 
o
w
n
e
r
 
 
 
 
/
/
 
a
l
s
o
 
u
s
e
d
 
b
y
 
a
 
f
r
e
s
h
 
L
e
f
t
U
p
;
 
r
e
n
d
e
r
i
n
g
 
c
o
n
s
u
m
e
s
 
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
 
C
e
l
l
s
.
 
 
 
 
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
 
c
e
n
t
r
e
 
 
 
 
 
 
 
 
.
c
e
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
l
a
t
c
h
.
o
r
i
g
i
n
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
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
i
n
p
u
t
:
:
c
a
m
e
r
a
:
:
c
u
r
s
o
r
_
o
v
e
r
_
b
a
t
t
l
e
f
i
e
l
d
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
c
u
r
s
o
r
_
c
e
l
l
(
s
t
a
t
e
)
,
 
 
 
 
 
 
 
 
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
t
r
.
p
l
a
c
e
m
e
n
t
_
o
r
i
g
i
n
_
a
t
_
c
u
r
s
o
r
(
c
e
l
l
)
)
;
 
 
 
 
l
e
t
 
o
v
e
r
l
a
y
s
 
=
 
s
t
a
t
e
.
o
v
e
r
l
a
y
_
r
e
g
i
s
t
r
y
(
)
;
 
 
 
 
l
e
t
 
p
r
e
v
i
e
w
 
=
 
l
a
t
c
h
.
p
l
a
c
e
(
o
r
i
g
i
n
,
 
|
(
r
x
,
 
r
y
)
|
 
{
 
 
 
 
 
 
 
 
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
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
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
_
w
i
t
h
_
o
v
e
r
l
a
y
s
(
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
,
 
r
u
l
e
s
,
 
&
o
w
n
e
r
,
 
t
y
p
e
_
i
d
,
 
r
x
,
 
r
y
,
 
o
v
e
r
l
a
y
s
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
)
;
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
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
_
l
a
t
c
h
 
=
 
l
a
t
c
h
;
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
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
p
l
a
c
e
m
e
n
t
_
p
r
e
v
i
e
w
 
=
 
p
r
e
v
i
e
w
;
}
/
/
/
 
A
d
m
i
t
 
t
h
e
 
v
o
x
e
l
 
m
o
d
e
l
s
 
a
n
d
 
g
r
o
w
 
t
h
e
 
S
H
P
 
a
t
l
a
s
 
w
h
e
n
 
t
h
e
 
a
t
l
a
s
 
c
h
e
c
k
 
f
i
n
d
s
 
a
/
/
/
 
c
h
a
n
g
e
d
 
l
o
o
k
 
t
h
e
y
 
l
a
c
k
,
 
a
n
d
 
a
g
a
i
n
 
a
f
t
e
r
 
a
 
g
r
o
w
t
h
 
p
u
b
l
i
s
h
e
s
.
 
A
 
n
e
w
 
v
o
x
e
l
/
/
/
 
m
o
d
e
l
'
s
 
p
i
c
t
u
r
e
s
 
a
r
e
 
d
r
a
w
n
 
t
h
e
 
f
i
r
s
t
 
t
i
m
e
 
a
 
f
r
a
m
e
 
s
h
o
w
s
 
t
h
e
m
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
r
e
n
d
e
r
:
:
u
n
i
t
_
a
t
l
a
s
:
:
a
d
m
i
t
_
w
o
r
l
d
_
m
o
d
e
l
s
`
]
)
;
 
t
h
e
 
S
H
P
 
r
a
s
t
e
r
 
r
u
n
s
 
o
n
/
/
/
 
a
 
w
o
r
k
e
r
 
(
[
`
E
n
t
i
t
y
A
t
l
a
s
G
r
o
w
t
h
:
:
s
t
a
r
t
`
]
)
 
a
n
d
 
[
`
p
u
b
l
i
s
h
_
e
n
t
i
t
y
_
a
t
l
a
s
_
g
r
o
w
t
h
`
]
/
/
/
 
c
o
m
p
l
e
t
e
s
 
i
t
.
 
R
e
u
s
e
s
 
t
h
e
 
p
r
o
c
e
s
s
 
a
s
s
e
t
 
m
a
n
a
g
e
r
 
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
r
e
a
t
i
n
g
 
a
 
n
e
w
/
/
/
 
o
n
e
 
(
a
v
o
i
d
s
 
r
e
-
o
p
e
n
i
n
g
 
a
l
l
 
M
I
X
 
a
r
c
h
i
v
e
s
 
f
r
o
m
 
d
i
s
k
)
.
/
/
/
/
/
/
 
[
`
E
n
t
i
t
y
A
t
l
a
s
G
r
o
w
t
h
:
:
s
t
a
r
t
`
]
:
 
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
e
n
t
i
t
y
_
a
t
l
a
s
_
g
r
o
w
t
h
:
:
E
n
t
i
t
y
A
t
l
a
s
G
r
o
w
t
h
:
:
s
t
a
r
t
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
e
n
t
i
t
y
_
a
t
l
a
s
e
s
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
)
 
{
 
 
 
 
/
/
 
T
h
e
 
r
e
f
r
e
s
h
 
a
s
k
s
 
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
'
s
 
o
b
j
e
c
t
s
,
 
w
h
i
c
h
 
t
h
e
 
w
o
r
l
d
 
c
o
p
y
 
b
e
s
i
d
e
 
 
 
 
/
/
 
a
 
l
e
n
t
 
t
i
c
k
 
l
a
c
k
s
:
 
a
 
r
e
f
r
e
s
h
 
a
s
k
e
d
 
t
h
e
n
 
(
a
 
g
r
o
w
t
h
 
p
u
b
l
i
s
h
e
d
 
b
e
s
i
d
e
 
t
h
e
 
 
 
 
/
/
 
t
i
c
k
)
 
w
a
i
t
s
 
f
o
r
 
t
h
e
 
t
i
c
k
'
s
 
t
a
i
l
.
 
 
 
 
l
e
t
 
l
e
n
t
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
i
s
_
l
e
n
t
(
)
;
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
.
a
t
l
a
s
_
r
e
f
r
e
s
h
_
o
w
e
d
 
=
 
l
e
n
t
;
 
 
 
 
i
f
 
l
e
n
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
 
S
o
m
e
(
r
t
)
 
=
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
s
i
m
_
r
u
n
t
i
m
e
.
r
u
n
t
i
m
e
(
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
a
s
s
e
t
_
m
a
n
a
g
e
r
)
 
=
 
s
t
a
t
e
.
p
r
o
c
e
s
s
_
a
s
s
e
t
s
.
m
a
n
a
g
e
r
(
)
 
e
l
s
e
 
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
t
l
a
s
 
r
e
f
r
e
s
h
 
s
k
i
p
p
e
d
:
 
n
o
 
a
s
s
e
t
 
m
a
n
a
g
e
r
 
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
)
;
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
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
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
;
 
 
 
 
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
u
n
i
t
_
a
t
l
a
s
:
:
a
d
m
i
t
_
w
o
r
l
d
_
m
o
d
e
l
s
(
 
 
 
 
 
 
 
 
&
m
u
t
 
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
.
u
n
i
t
_
a
t
l
a
s
,
 
 
 
 
 
 
 
 
r
t
.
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
,
 
 
 
 
 
 
 
 
a
s
s
e
t
_
m
a
n
a
g
e
r
,
 
 
 
 
 
 
 
 
S
o
m
e
(
&
r
t
.
r
e
s
o
u
r
c
e
s
.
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
r
t
.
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
 
 
 
 
 
 
 
 
s
t
a
t
e
.
r
e
n
d
e
r
e
r
.
g
p
u
.
d
e
v
i
c
e
.
l
i
m
i
t
s
(
)
.
m
a
x
_
t
e
x
t
u
r
e
_
d
i
m
e
n
s
i
o
n
_
2
d
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
h
o
u
s
e
_
c
o
l
o
r
s
 
=
 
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
 
 
 
 
 
 
 
 
.
r
e
l
a
t
i
o
n
_
c
o
l
o
r
_
m
a
p
 
 
 
 
 
 
 
 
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
.
h
o
u
s
e
_
c
o
l
o
r
_
m
a
p
)
;
 
 
 
 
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
.
a
t
l
a
s
_
g
r
o
w
t
h
.
s
t
a
r
t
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
e
n
d
e
r
:
:
e
n
t
i
t
y
_
a
t
l
a
s
_
g
r
o
w
t
h
:
:
G
r
o
w
t
h
S
o
u
r
c
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
:
 
&
r
t
.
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
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
:
 
S
o
m
e
(
&
r
t
.
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
t
_
m
a
n
a
g
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
_
c
o
l
o
r
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
h
e
a
t
e
r
_
n
a
m
e
:
 
&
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
.
t
h
e
a
t
e
r
_
n
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
t
h
e
a
t
e
r
_
e
x
t
:
 
&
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
.
t
h
e
a
t
e
r
_
e
x
t
,
 
 
 
 
 
 
 
 
 
 
 
 
m
a
x
_
t
e
x
t
u
r
e
_
d
i
m
e
n
s
i
o
n
_
2
d
:
 
s
t
a
t
e
.
r
e
n
d
e
r
e
r
.
g
p
u
.
d
e
v
i
c
e
.
l
i
m
i
t
s
(
)
.
m
a
x
_
t
e
x
t
u
r
e
_
d
i
m
e
n
s
i
o
n
_
2
d
,
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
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
.
s
p
r
i
t
e
_
a
t
l
a
s
.
a
s
_
r
e
f
(
)
,
 
 
 
 
)
;
 
 
 
 
/
/
 
A
 
g
r
o
w
t
h
 
t
h
i
s
 
f
o
u
n
d
 
r
u
n
n
i
n
g
 
c
h
e
c
k
s
 
t
h
e
 
w
h
o
l
e
 
w
o
r
l
d
 
a
g
a
i
n
 
o
n
c
e
 
i
t
 
 
 
 
/
/
 
p
u
b
l
i
s
h
e
s
 
(
`
p
u
b
l
i
s
h
_
e
n
t
i
t
y
_
a
t
l
a
s
_
g
r
o
w
t
h
`
)
.
 
 
 
 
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
 
 
 
 
 
 
 
 
.
a
t
l
a
s
_
c
h
e
c
k
 
 
 
 
 
 
 
 
.
c
h
e
c
k
e
d
(
&
r
t
.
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
,
 
h
o
u
s
e
_
c
o
l
o
r
s
)
;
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
 
t
h
e
 
f
i
n
i
s
h
e
d
 
a
t
l
a
s
 
g
r
o
w
t
h
s
 
b
e
f
o
r
e
 
a
 
p
i
c
t
u
r
e
 
i
s
 
j
u
d
g
e
d
,
 
t
h
e
n
 
s
t
a
r
t
/
/
/
 
t
h
e
 
g
r
o
w
t
h
s
 
t
h
e
 
w
o
r
l
d
 
s
t
i
l
l
 
n
e
e
d
s
.
 
`
w
a
i
t
`
 
b
l
o
c
k
s
 
u
n
t
i
l
 
n
o
n
e
 
r
u
n
s
,
 
s
o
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
s
 
d
r
a
w
 
c
o
m
p
l
e
t
e
 
a
t
l
a
s
e
s
 
a
n
d
 
n
e
v
e
r
 
d
e
p
e
n
d
 
o
n
 
w
o
r
k
e
r
 
t
i
m
i
n
g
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
 
p
u
b
l
i
s
h
_
e
n
t
i
t
y
_
a
t
l
a
s
_
g
r
o
w
t
h
(
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
,
 
w
a
i
t
:
 
b
o
o
l
)
 
{
 
 
 
 
l
o
o
p
 
{
 
 
 
 
 
 
 
 
l
e
t
 
g
p
u
 
=
 
&
s
t
a
t
e
.
r
e
n
d
e
r
e
r
.
g
p
u
;
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
&
m
u
t
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
m
a
t
c
h
_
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
;
 
 
 
 
 
 
 
 
i
f
 
!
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
.
a
t
l
a
s
_
g
r
o
w
t
h
.
p
u
b
l
i
s
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
g
p
u
.
d
e
v
i
c
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
g
p
u
.
q
u
e
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
t
a
t
e
.
r
e
n
d
e
r
e
r
.
b
a
t
c
h
_
r
e
n
d
e
r
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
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
.
s
p
r
i
t
e
_
a
t
l
a
s
,
 
 
 
 
 
 
 
 
 
 
 
 
w
a
i
t
,
 
 
 
 
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
r
e
f
r
e
s
h
_
e
n
t
i
t
y
_
a
t
l
a
s
e
s
(
s
t
a
t
e
)
;
 
 
 
 
 
 
 
 
i
f
 
!
w
a
i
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
 
 
 
 
}
}
/
/
/
 
U
p
s
e
r
t
 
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
 
o
c
c
u
p
i
e
d
-
o
v
e
r
l
a
y
 
e
n
t
r
i
e
s
 
i
n
t
o
 
`
s
t
a
t
e
.
o
v
e
r
l
a
y
s
`
.
/
/
/
/
/
/
 
B
a
c
k
g
r
o
u
n
d
:
 
t
h
e
 
o
v
e
r
l
a
y
 
r
e
n
d
e
r
e
r
 
i
t
e
r
a
t
e
s
 
`
s
t
a
t
e
.
o
v
e
r
l
a
y
s
`
,
 
t
h
e
 
s
t
a
t
i
c
 
l
i
s
t
/
/
/
 
l
o
a
d
e
d
 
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
'
s
 
`
[
O
v
e
r
l
a
y
P
a
c
k
]
`
.
 
S
i
m
-
s
i
d
e
 
m
u
t
a
t
i
o
n
s
 
t
h
a
t
 
c
r
e
a
t
e
 
n
e
w
/
/
/
 
o
v
e
r
l
a
y
 
c
e
l
l
s
 
(
T
I
B
T
R
E
 
o
r
e
 
s
p
a
w
n
,
 
o
r
e
_
g
r
o
w
t
h
 
s
p
r
e
a
d
)
 
u
p
d
a
t
e
 
`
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
`
/
/
/
 
b
u
t
 
n
e
v
e
r
 
t
o
u
c
h
e
d
 
`
s
t
a
t
e
.
o
v
e
r
l
a
y
s
`
,
 
s
o
 
t
h
e
 
n
e
w
 
c
e
l
l
s
 
w
e
r
e
 
i
n
v
i
s
i
b
l
e
 
e
v
e
n
/
/
/
 
t
h
o
u
g
h
 
t
h
e
i
r
 
s
i
m
 
s
t
a
t
e
 
a
n
d
 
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
 
w
e
r
e
 
c
o
r
r
e
c
t
.
 
A
 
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
 
a
l
s
o
/
/
/
 
b
e
 
c
l
e
a
r
e
d
 
a
n
d
 
l
a
t
e
r
 
r
e
c
e
i
v
e
 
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
 
o
v
e
r
l
a
y
 
v
a
r
i
a
n
t
;
 
t
h
e
 
r
e
n
d
e
r
e
r
 
o
n
l
y
/
/
/
 
a
c
c
e
p
t
s
 
l
i
v
e
 
d
a
t
a
 
w
h
e
n
 
t
h
e
 
c
a
c
h
e
d
 
i
d
e
n
t
i
t
y
 
m
a
t
c
h
e
s
.
 
T
h
i
s
 
s
y
n
c
 
t
h
e
r
e
f
o
r
e
/
/
/
 
i
n
s
e
r
t
s
 
a
b
s
e
n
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
 
a
n
d
 
u
p
d
a
t
e
s
 
i
d
e
n
t
i
t
y
 
p
l
u
s
 
f
r
a
m
e
 
i
n
 
p
l
a
c
e
 
f
o
r
/
/
/
 
e
x
i
s
t
i
n
g
 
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
 
C
a
n
d
i
d
a
t
e
s
 
m
a
y
 
b
e
 
o
n
e
 
f
r
a
m
e
'
s
 
d
e
l
t
a
 
o
r
 
t
h
e
 
f
u
l
l
 
l
i
v
e
/
/
/
 
o
c
c
u
p
i
e
d
 
s
e
t
 
r
e
t
u
r
n
e
d
 
a
f
t
e
r
 
s
n
a
p
s
h
o
t
 
r
e
s
t
o
r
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
/
/
 
C
l
e
a
r
e
d
 
c
a
c
h
e
d
 
e
n
t
r
i
e
s
 
a
r
e
 
r
e
n
d
e
r
-
i
n
e
r
t
 
b
e
c
a
u
s
e
 
t
h
e
 
r
e
n
d
e
r
e
r
 
t
r
e
a
t
s
 
l
i
v
e
/
/
/
 
`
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
`
 
s
t
a
t
e
 
a
s
 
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
;
 
a
 
l
a
t
e
r
 
o
c
c
u
p
i
e
d
 
u
p
d
a
t
e
 
o
r
 
p
o
s
t
-
l
o
a
d
/
/
/
 
s
n
a
p
s
h
o
t
 
r
e
p
l
a
c
e
s
 
t
h
e
i
r
 
s
t
a
l
e
 
i
d
e
n
t
i
t
y
.
 
U
n
r
e
l
a
t
e
d
 
e
n
t
r
i
e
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
 
o
r
d
e
r
/
/
/
 
a
n
d
 
f
i
e
l
d
s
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
 
u
p
s
e
r
t
_
o
c
c
u
p
i
e
d
_
o
v
e
r
l
a
y
_
r
e
n
d
e
r
_
e
n
t
r
i
e
s
(
 
 
 
 
s
t
a
t
e
:
 
&
m
u
t
 
A
p
p
S
t
a
t
e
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
s
:
 
V
e
c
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
o
v
e
r
l
a
y
:
:
O
v
e
r
l
a
y
E
n
t
r
y
>
,
)
 
{
 
 
 
 
l
e
t
 
s
y
n
c
e
d
 
=
 
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
s
t
a
t
e
 
 
 
 
 
 
 
 
.
m
a
t
c
h
_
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
 
 
 
 
 
 
 
 
.
o
v
e
r
l
a
y
s
 
 
 
 
 
 
 
 
.
u
p
s
e
r
t
_
o
c
c
u
p
i
e
d
(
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
)
;
 
 
 
 
i
f
 
s
y
n
c
e
d
 
!
=
 
0
 
{
 
 
 
 
 
 
 
 
l
o
g
:
:
t
r
a
c
e
!
(
 
 
 
 
 
 
 
 
 
 
 
 
"
S
y
n
c
e
d
 
{
}
 
o
c
c
u
p
i
e
d
 
c
e
l
l
s
 
f
r
o
m
 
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
 
t
o
 
s
t
a
t
e
.
o
v
e
r
l
a
y
s
"
,
 
 
 
 
 
 
 
 
 
 
 
 
s
y
n
c
e
d
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
}
/
/
 
T
h
e
 
s
l
o
t
-
r
e
t
a
i
n
i
n
g
 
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
 
u
p
s
e
r
t
 
l
i
v
e
s
 
o
n
 
O
v
e
r
l
a
y
R
e
n
d
e
r
I
n
d
e
x
 
(
F
0
8
)
;
/
/
 
i
t
s
 
c
o
n
t
r
a
c
t
 
t
e
s
t
s
 
m
o
v
e
d
 
w
i
t
h
 
i
t
.
 
T
e
s
t
s
 
h
e
r
e
 
d
r
i
v
e
 
t
h
e
 
i
n
d
e
x
 
d
i
r
e
c
t
l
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
 
u
p
s
e
r
t
_
o
v
e
r
l
a
y
_
e
n
t
r
i
e
s
(
 
 
 
 
e
x
i
s
t
i
n
g
:
 
&
m
u
t
 
V
e
c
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
o
v
e
r
l
a
y
:
:
O
v
e
r
l
a
y
E
n
t
r
y
>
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
s
:
 
V
e
c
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
o
v
e
r
l
a
y
:
:
O
v
e
r
l
a
y
E
n
t
r
y
>
,
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
l
e
t
 
m
u
t
 
i
n
d
e
x
 
=
 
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
o
v
e
r
l
a
y
_
i
n
d
e
x
:
:
O
v
e
r
l
a
y
R
e
n
d
e
r
I
n
d
e
x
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
 
 
 
 
i
n
d
e
x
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
r
o
m
_
s
o
u
r
c
e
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
t
a
k
e
(
e
x
i
s
t
i
n
g
)
)
;
 
 
 
 
l
e
t
 
s
y
n
c
e
d
 
=
 
i
n
d
e
x
.
u
p
s
e
r
t
_
o
c
c
u
p
i
e
d
(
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
)
;
 
 
 
 
*
e
x
i
s
t
i
n
g
 
=
 
i
n
d
e
x
.
a
s
_
s
l
i
c
e
(
)
.
t
o
_
v
e
c
(
)
;
 
 
 
 
s
y
n
c
e
d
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
 
s
c
r
e
e
n
_
p
o
i
n
t
_
t
o
_
w
o
r
l
d
(
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
s
c
r
e
e
n
_
x
:
 
f
3
2
,
 
s
c
r
e
e
n
_
y
:
 
f
3
2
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
 
 
 
 
s
c
r
e
e
n
_
p
o
i
n
t
_
t
o
_
w
o
r
l
d
_
w
i
t
h
_
c
a
m
e
r
a
(
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
a
m
e
r
a
_
x
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
c
a
m
e
r
a
_
y
,
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
s
t
a
t
e
.
m
a
t
c
h
_
s
t
a
t
e
.
i
n
p
u
t
.
z
o
o
m
_
l
e
v
e
l
,
 
 
 
 
)
}
/
/
/
 
U
n
d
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
 
v
i
e
w
 
t
r
a
n
s
f
o
r
m
 
b
e
f
o
r
e
 
r
e
s
o
l
v
i
n
g
 
a
 
t
a
c
t
i
c
a
l
 
c
l
i
c
k
.
 
K
e
e
p
/
/
/
 
s
u
b
p
i
x
e
l
s
 
h
e
r
e
:
 
t
h
e
 
s
h
a
r
e
d
 
t
a
c
t
i
c
a
l
 
i
n
v
e
r
s
e
 
o
w
n
s
 
p
i
x
e
l
 
q
u
a
n
t
i
z
a
t
i
o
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
 
s
c
r
e
e
n
_
p
o
i
n
t
_
t
o
_
w
o
r
l
d
_
w
i
t
h
_
c
a
m
e
r
a
(
 
 
 
 
s
c
r
e
e
n
:
 
(
f
3
2
,
 
f
3
2
)
,
 
 
 
 
c
a
m
e
r
a
:
 
(
f
3
2
,
 
f
3
2
)
,
 
 
 
 
z
o
o
m
:
 
f
3
2
,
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
 
 
 
 
/
/
 
S
c
r
e
e
n
 
p
i
x
e
l
 
/
 
z
o
o
m
 
=
 
w
o
r
l
d
 
o
f
f
s
e
t
 
f
r
o
m
 
c
a
m
e
r
a
 
t
o
p
-
l
e
f
t
.
 
 
 
 
(
s
c
r
e
e
n
.
0
 
/
 
z
o
o
m
 
+
 
c
a
m
e
r
a
.
0
,
 
s
c
r
e
e
n
.
1
 
/
 
z
o
o
m
 
+
 
c
a
m
e
r
a
.
1
)
}
/
/
/
 
B
o
r
r
o
w
 
c
u
r
r
e
n
t
 
r
e
a
l
-
c
e
l
l
 
l
e
v
e
l
s
 
a
n
d
 
f
l
a
g
s
 
f
o
r
 
t
h
e
 
i
n
v
e
r
s
e
.
 
T
h
e
r
e
 
i
s
 
n
o
 
a
p
p
/
/
/
 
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
 
t
o
 
i
n
v
a
l
i
d
a
t
e
 
a
f
t
e
r
 
c
o
l
l
a
p
s
e
,
 
t
i
l
e
 
c
h
a
n
g
e
s
 
o
r
 
w
o
r
l
d
 
r
e
p
l
a
c
e
m
e
n
t
.
/
/
/
 
N
a
t
i
v
e
 
6
D
6
7
4
C
 
r
e
s
o
l
v
e
s
 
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
 
c
e
l
l
 
b
e
f
o
r
e
 
r
e
a
d
i
n
g
 
l
e
v
e
l
/
0
x
1
0
0
/
0
x
8
0
0
;
 
s
e
e
/
/
/
 
t
o
o
l
s
/
b
r
i
d
g
e
_
c
l
i
c
k
_
s
t
a
t
e
_
o
r
a
c
l
e
/
R
E
A
D
M
E
.
m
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
 
t
a
c
t
i
c
a
l
_
c
e
l
l
s
(
 
 
 
 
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
d
y
n
 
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
a
c
t
i
c
a
l
C
e
l
l
L
o
o
k
u
p
>
 
{
 
 
 
 
s
i
m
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
(
)
 
 
 
 
 
 
 
 
.
m
a
p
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
 
a
s
 
&
d
y
n
 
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
a
c
t
i
c
a
l
C
e
l
l
L
o
o
k
u
p
)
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
 
o
w
n
e
r
 
f
o
r
 
w
o
r
l
d
-
s
p
a
c
e
 
p
o
i
n
t
 
-
>
 
m
a
p
-
c
e
l
l
 
r
e
s
o
l
u
t
i
o
n
 
i
n
 
t
h
e
 
a
p
p
 
l
a
y
e
r
.
/
/
/
/
/
/
 
A
n
y
 
a
p
p
 
c
o
d
e
 
t
h
a
t
 
a
l
r
e
a
d
y
 
h
a
s
 
w
o
r
l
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
 
s
h
o
u
l
d
 
u
s
e
 
t
h
i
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
/
/
/
 
r
e
-
c
a
l
l
i
n
g
 
t
h
e
 
t
a
c
t
i
c
a
l
 
i
n
v
e
r
s
e
 
i
n
l
i
n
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
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
(
 
 
 
 
w
o
r
l
d
_
x
:
 
f
3
2
,
 
 
 
 
w
o
r
l
d
_
y
:
 
f
3
2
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
d
y
n
 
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
a
c
t
i
c
a
l
C
e
l
l
L
o
o
k
u
p
>
,
)
 
-
>
 
(
u
1
6
,
 
u
1
6
)
 
{
 
 
 
 
l
e
t
 
i
n
v
e
r
s
e
 
=
 
t
e
r
r
a
i
n
:
:
s
c
r
e
e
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
t
a
c
t
i
c
a
l
_
i
n
v
e
r
s
e
(
 
 
 
 
 
 
 
 
w
o
r
l
d
_
x
,
 
 
 
 
 
 
 
 
w
o
r
l
d
_
y
,
 
 
 
 
 
 
 
 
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
a
c
t
i
c
a
l
I
n
v
e
r
s
e
C
o
n
t
e
x
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
p
o
r
t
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
 
 
 
 
 
 
 
 
 
 
 
 
v
i
e
w
p
o
r
t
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
 
 
 
 
 
 
 
 
}
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
(
i
s
o
_
r
x
,
 
i
s
o
_
r
y
)
 
=
 
m
a
t
c
h
 
i
n
v
e
r
s
e
 
{
 
 
 
 
 
 
 
 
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
a
c
t
i
c
a
l
I
n
v
e
r
s
e
R
e
s
u
l
t
:
:
C
e
l
l
 
{
 
r
x
,
 
r
y
 
}
 
 
 
 
 
 
 
 
|
 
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
a
c
t
i
c
a
l
I
n
v
e
r
s
e
R
e
s
u
l
t
:
:
F
a
l
l
b
a
c
k
 
{
 
r
x
,
 
r
y
 
}
 
=
>
 
(
r
x
,
 
r
y
)
,
 
 
 
 
}
;
 
 
 
 
(
 
 
 
 
 
 
 
 
/
/
 
C
u
r
r
e
n
t
 
R
u
s
t
 
a
p
p
 
c
a
l
l
e
r
s
 
e
x
p
e
c
t
 
a
 
c
o
n
c
r
e
t
e
 
i
n
-
m
a
p
 
c
e
l
l
.
 
K
e
e
p
 
t
h
i
s
 
 
 
 
 
 
 
 
/
/
 
c
l
a
m
p
 
i
s
o
l
a
t
e
d
 
h
e
r
e
 
u
n
t
i
l
 
o
f
f
-
m
a
p
 
s
e
n
t
i
n
e
l
 
b
e
h
a
v
i
o
r
 
i
s
 
m
o
d
e
l
e
d
.
 
 
 
 
 
 
 
 
i
s
o
_
r
x
.
r
o
u
n
d
(
)
.
m
a
x
(
0
.
0
)
 
a
s
 
u
1
6
,
 
 
 
 
 
 
 
 
i
s
o
_
r
y
.
r
o
u
n
d
(
)
.
m
a
x
(
0
.
0
)
 
a
s
 
u
1
6
,
 
 
 
 
)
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
 
o
w
n
e
r
 
f
o
r
 
s
c
r
e
e
n
-
s
p
a
c
e
 
c
u
r
s
o
r
 
-
>
 
m
a
p
-
c
e
l
l
 
r
e
s
o
l
u
t
i
o
n
 
i
n
 
t
h
e
 
a
p
p
 
l
a
y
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
 
i
s
 
t
h
e
 
e
n
t
r
y
 
p
o
i
n
t
 
U
I
/
i
n
p
u
t
 
c
o
d
e
 
s
h
o
u
l
d
 
u
s
e
 
w
h
e
n
 
s
t
a
r
t
i
n
g
 
f
r
o
m
 
s
c
r
e
e
n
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
 
c
a
m
e
r
a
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
c
r
e
e
n
_
p
o
i
n
t
_
t
o
_
w
o
r
l
d
_
c
e
l
l
(
 
 
 
 
s
t
a
t
e
:
 
&
A
p
p
S
t
a
t
e
,
 
 
 
 
s
c
r
e
e
n
_
x
:
 
f
3
2
,
 
 
 
 
s
c
r
e
e
n
_
y
:
 
f
3
2
,
)
 
-
>
 
(
u
1
6
,
 
u
1
6
)
 
{
 
 
 
 
l
e
t
 
(
w
o
r
l
d
_
x
,
 
w
o
r
l
d
_
y
)
 
=
 
s
c
r
e
e
n
_
p
o
i
n
t
_
t
o
_
w
o
r
l
d
(
s
t
a
t
e
,
 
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
;
 
 
 
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
(
 
 
 
 
 
 
 
 
w
o
r
l
d
_
x
,
 
 
 
 
 
 
 
 
w
o
r
l
d
_
y
,
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
s
i
m
_
v
i
e
w
(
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
v
i
e
w
|
 
t
a
c
t
i
c
a
l
_
c
e
l
l
s
(
v
i
e
w
.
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
(
)
)
)
,
 
 
 
 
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
a
p
p
_
m
a
t
c
h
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
{
 
 
 
 
 
 
 
 
E
x
a
c
t
S
t
e
p
E
r
r
o
r
,
 
E
x
a
c
t
S
t
e
p
R
e
c
e
i
p
t
,
 
f
r
a
m
e
_
t
i
c
k
s
_
i
n
l
i
n
e
,
 
u
p
s
e
r
t
_
o
v
e
r
l
a
y
_
e
n
t
r
i
e
s
,
 
 
 
 
 
 
 
 
v
a
l
i
d
a
t
e
_
e
x
a
c
t
_
s
t
e
p
_
r
e
c
e
i
p
t
,
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
,
 
 
 
 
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
o
v
e
r
l
a
y
:
:
O
v
e
r
l
a
y
E
n
t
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
,
 
z
o
n
e
_
c
l
a
s
s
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
{
L
a
n
d
T
y
p
e
,
 
S
p
e
e
d
C
o
s
t
P
r
o
f
i
l
e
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
{
 
 
 
 
 
 
 
 
T
e
r
r
a
i
n
O
b
j
e
c
t
S
t
a
t
e
,
 
m
a
r
k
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
 
u
n
m
a
r
k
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
o
l
l
e
c
t
i
o
n
s
:
:
B
T
r
e
e
M
a
p
;
 
 
 
 
f
n
 
e
n
t
r
y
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
,
 
o
v
e
r
l
a
y
_
i
d
:
 
u
8
,
 
f
r
a
m
e
:
 
u
8
)
 
-
>
 
O
v
e
r
l
a
y
E
n
t
r
y
 
{
 
 
 
 
 
 
 
 
O
v
e
r
l
a
y
E
n
t
r
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
x
,
 
 
 
 
 
 
 
 
 
 
 
 
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
_
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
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
 
l
a
r
g
e
_
s
k
i
r
m
i
s
h
_
o
u
t
c
o
m
e
_
w
a
i
t
_
k
e
e
p
s
_
d
e
f
e
a
t
_
n
o
t
i
c
e
s
(
)
 
{
 
 
 
 
 
 
 
 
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
a
p
p
:
:
i
n
p
u
t
:
:
m
e
s
s
a
g
e
s
:
:
H
u
d
M
e
s
s
a
g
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
{
H
o
u
s
e
O
u
t
c
o
m
e
K
i
n
d
,
 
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
r
u
n
t
i
m
e
:
:
S
i
m
R
u
n
t
i
m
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
{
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
,
 
O
u
t
c
o
m
e
W
a
i
t
B
o
u
n
d
a
r
y
,
 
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
 
T
i
c
k
L
a
n
e
}
;
 
 
 
 
 
 
 
 
s
t
r
u
c
t
 
H
o
l
d
V
o
i
c
e
;
 
 
 
 
 
 
 
 
i
m
p
l
 
O
u
t
c
o
m
e
W
a
i
t
B
o
u
n
d
a
r
y
 
f
o
r
 
H
o
l
d
V
o
i
c
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
n
 
w
a
i
t
_
c
o
m
p
l
e
t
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
 
_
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
 
_
:
 
H
o
u
s
e
O
u
t
c
o
m
e
K
i
n
d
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
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
M
a
k
e
 
t
h
e
 
l
a
s
t
 
e
l
i
m
i
n
a
t
i
o
n
 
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
 
o
f
 
t
h
e
 
v
o
i
c
e
 
w
a
i
t
 
s
h
a
r
e
 
a
 
f
r
a
m
e
.
 
 
 
 
 
 
 
 
l
e
t
 
p
a
t
c
h
 
=
 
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
A
u
d
i
o
V
i
s
u
a
l
]
\
n
S
a
v
o
u
r
D
e
l
a
y
=
0
\
n
"
)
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
t
a
i
l
)
 
=
 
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
e
t
a
i
l
_
i
n
i
_
f
i
x
t
u
r
e
:
:
r
e
t
a
i
l
_
b
a
t
t
l
e
_
r
u
l
e
s
_
f
o
r
_
m
a
p
_
w
i
t
h
_
p
a
t
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
"
H
i
l
l
s
.
m
m
x
"
,
 
 
 
 
 
 
 
 
 
 
 
 
&
p
a
t
c
h
,
 
 
 
 
 
 
 
 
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
;
 
 
 
 
 
 
 
 
}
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
 
r
e
t
a
i
l
.
r
u
l
e
s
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
u
l
e
s
.
g
e
n
e
r
a
l
.
s
a
v
o
u
r
_
d
e
l
a
y
_
m
i
n
u
t
e
s
,
 
0
.
0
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
w
i
t
h
_
s
e
e
d
(
0
x
0
0
4
F
_
C
3
4
F
)
;
 
 
 
 
 
 
 
 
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
_
r
u
l
e
_
t
y
p
e
_
i
d
s
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
s
i
m
.
r
e
s
o
l
v
e
_
t
y
p
e
_
h
a
n
d
l
e
s
(
&
r
u
l
e
s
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
a
r
e
n
a
_
f
i
x
t
u
r
e
:
:
f
l
a
t
_
g
r
o
u
n
d
(
&
m
u
t
 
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
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
s
t
_
s
l
o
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
k
i
r
m
i
s
h
_
l
a
u
n
c
h
:
:
S
K
I
R
M
I
S
H
_
M
A
X
_
S
L
O
T
_
C
O
U
N
T
 
-
 
1
;
 
 
 
 
 
 
 
 
l
e
t
 
o
w
n
e
r
s
:
 
V
e
c
<
_
>
 
=
 
(
0
.
.
l
a
s
t
_
s
l
o
t
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
s
l
o
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
o
w
n
e
r
 
=
 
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
&
f
o
r
m
a
t
!
(
"
C
o
m
p
u
t
e
r
{
}
"
,
 
s
l
o
t
 
+
 
1
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
h
o
u
s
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
r
e
g
i
s
t
e
r
(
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
o
w
n
e
r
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
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
 
 
 
 
 
 
 
 
 
 
 
 
}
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
 
l
o
c
a
l
 
=
 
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
P
l
a
y
e
r
"
)
;
 
 
 
 
 
 
 
 
s
i
m
.
h
o
u
s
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
r
e
g
i
s
t
e
r
(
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
l
o
c
a
l
,
 
0
,
 
N
o
n
e
,
 
t
r
u
e
,
 
0
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
e
s
s
i
o
n
 
=
 
s
i
m
.
s
e
s
s
i
o
n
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
;
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
.
s
e
t
_
g
a
m
e
_
m
o
d
e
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
;
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
.
s
e
t
_
c
u
r
r
e
n
t
_
h
o
u
s
e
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
l
o
c
a
l
)
)
;
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
.
s
e
t
_
t
i
c
k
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
0
_
0
0
0
)
;
 
 
 
 
 
 
 
 
s
e
s
s
i
o
n
.
s
e
t
_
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
0
_
0
0
0
)
;
 
 
 
 
 
 
 
 
s
i
m
.
s
p
a
w
n
_
o
b
j
e
c
t
(
"
G
A
C
N
S
T
"
,
 
"
P
l
a
y
e
r
"
,
 
1
0
,
 
1
0
,
 
0
,
 
&
r
u
l
e
s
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
t
h
e
 
p
l
a
y
e
r
 
h
o
l
d
s
 
a
 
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
 
y
a
r
d
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
r
u
n
t
i
m
e
 
=
 
S
i
m
R
u
n
t
i
m
e
:
:
f
r
o
m
_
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
(
s
i
m
)
;
 
 
 
 
 
 
 
 
r
u
n
t
i
m
e
.
r
e
s
o
u
r
c
e
s
_
m
u
t
(
)
.
r
u
l
e
s
 
=
 
r
u
l
e
s
;
 
 
 
 
 
 
 
 
l
e
t
 
f
i
r
s
t
 
=
 
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
a
d
v
a
n
c
e
_
f
r
a
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
[
]
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
6
7
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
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
e
m
p
t
y
(
)
.
w
i
t
h
_
o
u
t
c
o
m
e
_
w
a
i
t
(
&
m
u
t
 
H
o
l
d
V
o
i
c
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
f
i
r
s
t
.
o
u
t
c
o
m
e
_
w
a
i
t
i
n
g
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
e
s
s
a
g
e
s
 
=
 
|
o
u
t
p
u
t
,
 
r
u
n
t
i
m
e
:
 
&
S
i
m
R
u
n
t
i
m
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
f
r
a
m
e
_
h
u
d
_
m
e
s
s
a
g
e
s
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
p
u
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
u
n
t
i
m
e
.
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
r
u
n
t
i
m
e
.
r
e
s
o
u
r
c
e
s
.
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
"
P
l
a
y
e
r
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
d
e
f
e
a
t
s
:
 
V
e
c
<
_
>
 
=
 
m
e
s
s
a
g
e
s
(
&
f
i
r
s
t
,
 
&
r
u
n
t
i
m
e
)
 
 
 
 
 
 
 
 
 
 
 
 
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
(
|
m
e
s
s
a
g
e
|
 
m
a
t
c
h
 
m
e
s
s
a
g
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
H
u
d
M
e
s
s
a
g
e
:
:
P
l
a
y
e
r
D
e
f
e
a
t
e
d
(
h
o
u
s
e
)
 
=
>
 
S
o
m
e
(
h
o
u
s
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
_
 
=
>
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
}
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
 
l
a
s
t
 
=
 
r
u
n
t
i
m
e
.
r
e
s
u
m
e
_
o
u
t
c
o
m
e
_
w
a
i
t
(
&
m
u
t
 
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
e
m
p
t
y
(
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
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
m
e
s
s
a
g
e
s
(
&
l
a
s
t
,
 
&
r
u
n
t
i
m
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
a
l
l
(
|
m
e
s
s
a
g
e
|
 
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
m
e
s
s
a
g
e
,
 
H
u
d
M
e
s
s
a
g
e
:
:
P
l
a
y
e
r
D
e
f
e
a
t
e
d
(
_
)
)
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
v
e
r
d
i
c
t
 
=
 
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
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
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
y
_
o
u
t
c
o
m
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
k
i
n
d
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
v
e
r
d
i
c
t
,
 
H
o
u
s
e
O
u
t
c
o
m
e
K
i
n
d
:
:
V
i
c
t
o
r
y
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
b
a
n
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
o
u
t
c
o
m
e
_
b
a
n
n
e
r
:
:
O
u
t
c
o
m
e
B
a
n
n
e
r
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
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
(
d
e
f
e
a
t
s
.
l
e
n
(
)
,
 
b
a
n
n
e
r
.
h
o
l
d
_
o
n
_
e
x
i
t
(
v
e
r
d
i
c
t
,
 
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
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
o
w
n
e
r
s
.
l
e
n
(
)
,
 
t
r
u
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
e
a
c
h
 
d
e
f
e
a
t
 
n
o
t
i
c
e
 
s
u
r
v
i
v
e
s
,
 
a
n
d
 
a
 
v
e
r
d
i
c
t
 
t
h
a
t
 
h
a
d
 
n
o
 
d
r
a
w
 
g
e
t
s
 
a
 
h
o
l
d
"
,
 
 
 
 
 
 
 
 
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
d
e
f
e
a
t
s
,
 
o
w
n
e
r
s
)
;
 
 
 
 
 
 
 
 
b
a
n
n
e
r
.
r
e
c
o
r
d
_
p
r
e
s
e
n
t
e
d
(
S
o
m
e
(
v
e
r
d
i
c
t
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
b
a
n
n
e
r
.
h
o
l
d
_
o
n
_
e
x
i
t
(
v
e
r
d
i
c
t
,
 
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
)
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
O
n
l
i
n
e
 
N
e
u
t
r
a
l
 
a
n
d
 
S
p
e
c
i
a
l
 
k
e
e
p
 
t
h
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
o
r
'
s
 
w
h
i
t
e
 
l
a
s
e
r
 
c
o
l
o
u
r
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
 
n
e
u
t
r
a
l
_
a
n
d
_
s
p
e
c
i
a
l
_
l
a
s
e
r
s
_
s
t
a
y
_
w
h
i
t
e
_
o
n
l
i
n
e
(
)
 
{
 
 
 
 
 
 
 
 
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
w
i
t
h
_
s
e
e
d
(
1
)
;
 
 
 
 
 
 
 
 
s
i
m
.
s
e
s
s
i
o
n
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
s
e
t
_
g
a
m
e
_
m
o
d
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
:
:
f
r
o
m
_
l
e
g
a
c
y
_
n
o
n
z
e
r
o
(
t
r
u
e
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
n
e
u
t
r
a
l
 
=
 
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
t
e
r
n
(
"
N
e
u
t
r
a
l
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
u
n
t
i
m
e
 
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
r
u
n
t
i
m
e
:
:
S
i
m
R
u
n
t
i
m
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
:
 
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
o
u
r
c
e
s
:
 
s
t
d
:
:
s
y
n
c
:
:
A
r
c
:
:
n
e
w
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
r
u
n
t
i
m
e
:
:
S
i
m
R
e
s
o
u
r
c
e
s
:
:
e
m
p
t
y
(
)
)
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
c
o
l
o
r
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
C
o
l
o
r
M
a
p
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
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
h
o
u
s
e
_
l
a
s
e
r
_
r
g
b
(
S
o
m
e
(
&
r
u
n
t
i
m
e
)
,
 
&
c
o
l
o
r
s
,
 
n
e
u
t
r
a
l
)
,
 
 
 
 
 
 
 
 
 
 
 
 
[
0
x
F
F
;
 
3
]
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
c
a
t
c
h
-
u
p
 
f
r
a
m
e
 
g
o
e
s
 
t
o
 
t
h
e
 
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
 
t
h
r
e
a
d
 
w
h
e
n
 
l
e
n
d
i
n
g
 
i
s
 
 
 
 
/
/
/
 
m
e
a
s
u
r
e
d
 
c
h
e
a
p
e
r
,
 
a
 
f
r
a
m
e
 
t
h
a
t
 
h
a
s
h
e
s
 
g
o
e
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
 
e
s
t
i
m
a
t
e
 
 
 
 
/
/
/
 
s
a
y
s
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
t
 
t
i
c
k
 
h
e
r
e
 
a
s
 
b
e
f
o
r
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
 
c
o
s
t
l
y
_
f
r
a
m
e
s
_
g
o
_
t
o
_
t
h
e
_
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
_
t
h
r
e
a
d
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
s
 
=
 
|
n
|
 
S
o
m
e
(
s
t
d
:
:
t
i
m
e
:
:
D
u
r
a
t
i
o
n
:
:
f
r
o
m
_
m
i
l
l
i
s
(
n
)
)
;
 
 
 
 
 
 
 
 
/
/
 
(
h
a
s
h
e
s
,
 
a
n
o
t
h
e
r
 
p
a
s
s
 
f
o
l
l
o
w
s
,
 
l
a
s
t
 
l
e
n
t
 
c
o
s
t
,
 
e
x
p
e
c
t
e
d
 
c
o
s
t
)
 
 
 
 
 
 
 
 
l
e
t
 
i
n
l
i
n
e
 
=
 
|
h
a
s
h
e
s
,
 
f
o
l
l
o
w
s
,
 
l
e
n
t
,
 
e
x
p
e
c
t
e
d
:
 
O
p
t
i
o
n
<
_
>
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
_
t
i
c
k
s
_
i
n
l
i
n
e
(
f
a
l
s
e
,
 
f
a
l
s
e
,
 
h
a
s
h
e
s
,
 
f
o
l
l
o
w
s
,
 
l
e
n
t
,
 
e
x
p
e
c
t
e
d
.
u
n
w
r
a
p
(
)
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
A
n
o
t
h
e
r
 
p
a
s
s
 
f
o
l
l
o
w
s
:
 
l
e
n
t
 
w
h
e
n
 
t
h
e
 
l
a
s
t
 
l
e
n
t
 
f
r
a
m
e
 
c
o
s
t
 
l
e
s
s
.
 
 
 
 
 
 
 
 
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
l
i
n
e
(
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
,
 
m
s
(
1
)
,
 
m
s
(
4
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
i
n
l
i
n
e
(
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
,
 
m
s
(
4
)
,
 
m
s
(
1
)
)
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
f
r
a
m
e
 
t
h
a
t
 
h
a
s
h
e
s
 
g
o
e
s
,
 
e
v
e
n
 
w
i
t
h
 
l
e
n
d
i
n
g
 
d
e
a
r
e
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
!
i
n
l
i
n
e
(
t
r
u
e
,
 
t
r
u
e
,
 
m
s
(
4
)
,
 
m
s
(
1
)
)
)
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
l
a
s
t
 
f
r
a
m
e
 
o
f
 
a
 
p
a
s
s
,
 
l
e
n
d
i
n
g
 
d
e
a
r
e
r
:
 
h
e
r
e
,
 
a
s
 
b
e
f
o
r
e
.
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
i
n
l
i
n
e
(
f
a
l
s
e
,
 
f
a
l
s
e
,
 
m
s
(
4
)
,
 
m
s
(
1
)
)
)
;
 
 
 
 
 
 
 
 
/
/
 
F
r
a
m
e
 
s
t
e
p
p
i
n
g
 
a
n
d
 
e
x
a
c
t
 
s
t
e
p
s
 
a
l
w
a
y
s
 
t
i
c
k
 
h
e
r
e
.
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
f
r
a
m
e
_
t
i
c
k
s
_
i
n
l
i
n
e
(
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
m
s
(
1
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
 
g
s
i
_
0
4
_
1
0
_
d
y
n
a
m
i
c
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
r
e
b
u
i
l
d
_
r
e
f
r
e
s
h
e
s
_
t
h
e
_
p
a
t
h
_
g
r
i
d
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
I
n
f
a
n
t
r
y
T
y
p
e
s
]
\
n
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
[
A
i
r
c
r
a
f
t
T
y
p
e
s
]
\
n
[
B
u
i
l
d
i
n
g
T
y
p
e
s
]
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
 
=
 
S
p
e
e
d
C
o
s
t
P
r
o
f
i
l
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
o
t
:
 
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
3
2
B
i
t
s
:
:
O
N
E
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
r
a
c
k
:
 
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
3
2
B
i
t
s
:
:
O
N
E
)
,
 
 
 
 
 
 
 
 
 
 
 
 
w
h
e
e
l
:
 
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
3
2
B
i
t
s
:
:
O
N
E
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
l
o
a
t
:
 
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
3
2
B
i
t
s
:
:
O
N
E
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
m
p
h
i
b
i
o
u
s
:
 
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
3
2
B
i
t
s
:
:
O
N
E
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
l
o
a
t
_
b
e
a
c
h
:
 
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
3
2
B
i
t
s
:
:
O
N
E
)
,
 
 
 
 
 
 
 
 
 
 
 
 
h
o
v
e
r
:
 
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
3
2
B
i
t
s
:
:
O
N
E
)
,
 
 
 
 
 
 
 
 
 
 
 
 
w
i
n
g
e
d
:
 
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
3
2
B
i
t
s
:
:
O
N
E
)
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
 
 
 
 
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
v
e
c
!
[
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
i
l
e
s
e
t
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
a
n
d
_
t
y
p
e
:
 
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
C
l
e
a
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
z
o
n
e
_
t
y
p
e
:
 
z
o
n
e
_
c
l
a
s
s
:
:
G
R
O
U
N
D
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
a
s
e
_
l
a
n
d
_
t
y
p
e
:
 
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
C
l
e
a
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
0
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
]
,
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
*
s
i
m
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
 
=
 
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
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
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
 
t
r
e
e
 
=
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
 
=
 
T
e
r
r
a
i
n
O
b
j
e
c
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
1
,
 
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
n
t
e
r
n
(
"
T
R
E
E
0
1
"
)
,
 
0
,
 
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
.
s
e
t
_
h
e
a
l
t
h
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
1
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
.
s
e
t
_
m
a
x
_
h
e
a
l
t
h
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
1
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
.
s
e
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
_
b
i
t
s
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
7
)
;
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
m
a
r
k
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
c
c
u
p
a
t
i
o
n
(
&
t
r
e
e
,
 
s
i
m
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
s
_
m
u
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
r
e
b
u
i
l
d
_
d
y
n
a
m
i
c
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
(
&
r
u
l
e
s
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
s
i
m
.
p
a
t
h
_
g
r
i
d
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
t
e
r
r
a
i
n
"
)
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
0
,
 
0
)
)
;
 
 
 
 
 
 
 
 
u
n
m
a
r
k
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
c
c
u
p
a
t
i
o
n
(
&
t
r
e
e
,
 
s
i
m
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
s
_
m
u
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
r
e
b
u
i
l
d
_
d
y
n
a
m
i
c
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
(
&
r
u
l
e
s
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
p
a
t
h
_
g
r
i
d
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
t
e
r
r
a
i
n
"
)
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
0
,
 
0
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
 
u
p
s
e
r
t
_
u
p
d
a
t
e
s
_
e
x
i
s
t
i
n
g
_
a
n
d
_
i
n
s
e
r
t
s
_
a
b
s
e
n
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
s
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
x
i
s
t
i
n
g
 
=
 
v
e
c
!
[
e
n
t
r
y
(
5
,
 
5
,
 
2
,
 
0
)
]
;
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
v
e
c
!
[
e
n
t
r
y
(
5
,
 
5
,
 
2
,
 
3
)
,
 
e
n
t
r
y
(
6
,
 
6
,
 
2
,
 
0
)
]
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
s
e
r
t
_
o
v
e
r
l
a
y
_
e
n
t
r
i
e
s
(
&
m
u
t
 
e
x
i
s
t
i
n
g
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
s
)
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
_
e
q
!
(
e
x
i
s
t
i
n
g
.
l
e
n
(
)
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
_
e
q
!
(
e
x
i
s
t
i
n
g
[
0
]
.
f
r
a
m
e
,
 
3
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
(
e
x
i
s
t
i
n
g
[
1
]
.
r
x
,
 
e
x
i
s
t
i
n
g
[
1
]
.
r
y
)
,
 
(
6
,
 
6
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
 
u
p
s
e
r
t
_
r
e
u
s
e
s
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
_
w
i
t
h
i
n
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
l
i
s
t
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
x
i
s
t
i
n
g
:
 
V
e
c
<
O
v
e
r
l
a
y
E
n
t
r
y
>
 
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
 
=
 
v
e
c
!
[
e
n
t
r
y
(
7
,
 
7
,
 
2
,
 
0
)
,
 
e
n
t
r
y
(
7
,
 
7
,
 
2
,
 
5
)
,
 
e
n
t
r
y
(
8
,
 
8
,
 
2
,
 
0
)
]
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
s
e
r
t
_
o
v
e
r
l
a
y
_
e
n
t
r
i
e
s
(
&
m
u
t
 
e
x
i
s
t
i
n
g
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
s
)
,
 
3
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
e
x
i
s
t
i
n
g
.
l
e
n
(
)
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
_
e
q
!
(
(
e
x
i
s
t
i
n
g
[
0
]
.
r
x
,
 
e
x
i
s
t
i
n
g
[
0
]
.
r
y
)
,
 
(
7
,
 
7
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
e
x
i
s
t
i
n
g
[
0
]
.
f
r
a
m
e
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
_
e
q
!
(
(
e
x
i
s
t
i
n
g
[
1
]
.
r
x
,
 
e
x
i
s
t
i
n
g
[
1
]
.
r
y
)
,
 
(
8
,
 
8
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
 
u
p
s
e
r
t
_
e
m
p
t
y
_
i
n
p
u
t
s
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
x
i
s
t
i
n
g
:
 
V
e
c
<
O
v
e
r
l
a
y
E
n
t
r
y
>
 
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
:
 
V
e
c
<
O
v
e
r
l
a
y
E
n
t
r
y
>
 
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
s
e
r
t
_
o
v
e
r
l
a
y
_
e
n
t
r
i
e
s
(
&
m
u
t
 
e
x
i
s
t
i
n
g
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
s
)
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
!
(
e
x
i
s
t
i
n
g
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
 
u
p
s
e
r
t
_
i
d
e
n
t
i
c
a
l
_
e
x
i
s
t
i
n
g
_
e
n
t
r
i
e
s
_
i
s
_
a
_
n
o
o
p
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
x
i
s
t
i
n
g
 
=
 
v
e
c
!
[
e
n
t
r
y
(
1
,
 
1
,
 
2
,
 
0
)
,
 
e
n
t
r
y
(
2
,
 
2
,
 
3
,
 
5
)
]
;
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
e
x
i
s
t
i
n
g
.
c
l
o
n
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
s
e
r
t
_
o
v
e
r
l
a
y
_
e
n
t
r
i
e
s
(
&
m
u
t
 
e
x
i
s
t
i
n
g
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
s
)
,
 
0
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
 
g
s
i
_
0
4
_
0
9
_
r
e
n
d
e
r
_
h
a
n
d
o
f
f
_
r
e
p
l
a
c
e
s
_
r
e
g
e
r
m
i
n
a
t
e
d
_
o
v
e
r
l
a
y
_
v
a
r
i
a
n
t
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
o
l
d
_
v
a
r
i
a
n
t
 
=
 
e
n
t
r
y
(
4
,
 
4
,
 
2
,
 
7
)
;
 
 
 
 
 
 
 
 
l
e
t
 
u
n
t
o
u
c
h
e
d
 
=
 
e
n
t
r
y
(
5
,
 
4
,
 
9
9
,
 
3
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
r
e
n
d
e
r
_
e
n
t
r
i
e
s
 
=
 
v
e
c
!
[
o
l
d
_
v
a
r
i
a
n
t
.
c
l
o
n
e
(
)
,
 
u
n
t
o
u
c
h
e
d
.
c
l
o
n
e
(
)
]
;
 
 
 
 
 
 
 
 
l
e
t
 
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
 
=
 
v
e
c
!
[
e
n
t
r
y
(
4
,
 
4
,
 
3
,
 
1
)
]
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
s
e
r
t
_
o
v
e
r
l
a
y
_
e
n
t
r
i
e
s
(
&
m
u
t
 
r
e
n
d
e
r
_
e
n
t
r
i
e
s
,
 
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
)
,
 
 
 
 
 
 
 
 
 
 
 
 
1
 
 
 
 
 
 
 
 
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
e
n
d
e
r
_
e
n
t
r
i
e
s
.
l
e
n
(
)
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
_
e
q
!
(
(
r
e
n
d
e
r
_
e
n
t
r
i
e
s
[
0
]
.
r
x
,
 
r
e
n
d
e
r
_
e
n
t
r
i
e
s
[
0
]
.
r
y
)
,
 
(
4
,
 
4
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
r
e
n
d
e
r
_
e
n
t
r
i
e
s
[
0
]
.
o
v
e
r
l
a
y
_
i
d
,
 
3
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
e
n
d
e
r
_
e
n
t
r
i
e
s
[
0
]
.
f
r
a
m
e
,
 
1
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
e
n
d
e
r
_
e
n
t
r
i
e
s
[
1
]
.
o
v
e
r
l
a
y
_
i
d
,
 
u
n
t
o
u
c
h
e
d
.
o
v
e
r
l
a
y
_
i
d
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
e
n
d
e
r
_
e
n
t
r
i
e
s
[
1
]
.
f
r
a
m
e
,
 
u
n
t
o
u
c
h
e
d
.
f
r
a
m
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
 
e
x
a
c
t
_
r
e
c
e
i
p
t
_
a
c
c
e
p
t
s
_
o
n
e
_
w
r
a
p
p
i
n
g
_
g
a
m
e
p
l
a
y
_
f
r
a
m
e
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
e
c
e
i
p
t
 
=
 
E
x
a
c
t
S
t
e
p
R
e
c
e
i
p
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
b
e
f
o
r
e
:
 
9
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
a
f
t
e
r
:
 
1
0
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
_
b
e
f
o
r
e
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
_
a
f
t
e
r
:
 
0
,
 
 
 
 
 
 
 
 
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
v
a
l
i
d
a
t
e
_
e
x
a
c
t
_
s
t
e
p
_
r
e
c
e
i
p
t
(
r
e
c
e
i
p
t
)
,
 
O
k
(
(
)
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
 
e
x
a
c
t
_
r
e
c
e
i
p
t
_
r
e
j
e
c
t
s
_
z
e
r
o
_
o
r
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
f
r
a
m
e
_
a
d
v
a
n
c
e
s
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
e
c
e
i
p
t
 
=
 
|
t
i
c
k
_
a
f
t
e
r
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
_
a
f
t
e
r
|
 
E
x
a
c
t
S
t
e
p
R
e
c
e
i
p
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
b
e
f
o
r
e
:
 
1
0
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
a
f
t
e
r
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
_
b
e
f
o
r
e
:
 
2
0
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
_
a
f
t
e
r
,
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
v
a
l
i
d
a
t
e
_
e
x
a
c
t
_
s
t
e
p
_
r
e
c
e
i
p
t
(
r
e
c
e
i
p
t
(
1
0
,
 
2
1
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
E
x
a
c
t
S
t
e
p
E
r
r
o
r
:
:
T
i
c
k
D
e
l
t
a
 
{
 
a
c
t
u
a
l
:
 
0
 
}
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
 
 
 
 
 
 
 
 
 
 
 
 
v
a
l
i
d
a
t
e
_
e
x
a
c
t
_
s
t
e
p
_
r
e
c
e
i
p
t
(
r
e
c
e
i
p
t
(
1
1
,
 
2
0
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
E
x
a
c
t
S
t
e
p
E
r
r
o
r
:
:
F
r
a
m
e
D
e
l
t
a
 
{
 
a
c
t
u
a
l
:
 
0
 
}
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
 
 
 
 
 
 
 
 
 
 
 
 
v
a
l
i
d
a
t
e
_
e
x
a
c
t
_
s
t
e
p
_
r
e
c
e
i
p
t
(
r
e
c
e
i
p
t
(
1
1
,
 
2
2
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
E
x
a
c
t
S
t
e
p
E
r
r
o
r
:
:
F
r
a
m
e
D
e
l
t
a
 
{
 
a
c
t
u
a
l
:
 
2
 
}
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
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
_
r
o
u
n
d
_
t
r
i
p
s
_
g
r
o
u
n
d
_
i
s
o
_
a
n
c
h
o
r
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
r
x
,
 
r
y
,
 
z
)
 
=
 
(
1
0
_
u
1
6
,
 
5
_
u
1
6
,
 
4
_
u
8
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
w
o
r
l
d
_
x
,
 
w
o
r
l
d
_
y
)
 
=
 
(
1
5
0
.
0
,
 
1
8
0
.
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
h
e
i
g
h
t
_
m
a
p
 
=
 
B
T
r
e
e
M
a
p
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
 
h
x
 
i
n
 
8
.
.
=
1
2
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
h
y
 
i
n
 
3
.
.
=
7
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
_
m
a
p
.
i
n
s
e
r
t
(
(
h
x
,
 
h
y
)
,
 
z
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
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
a
c
t
i
c
a
l
C
e
l
l
F
i
x
t
u
r
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
v
e
l
s
:
 
&
h
e
i
g
h
t
_
m
a
p
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
s
:
 
N
o
n
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
r
x
,
 
r
y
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
 
h
i
g
h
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
i
c
k
i
n
g
_
r
o
u
n
d
_
t
r
i
p
s
_
c
a
m
e
r
a
_
a
n
d
_
z
o
o
m
(
)
 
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
 
(
0
.
.
3
2
)
 
 
 
 
 
 
 
 
 
 
 
 
.
f
l
a
t
_
m
a
p
(
|
r
y
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
0
.
.
3
2
)
.
m
a
p
(
m
o
v
e
 
|
r
x
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
=
 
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
:
:
c
l
e
a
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
r
x
,
 
r
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
=
 
1
6
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
 
t
e
r
r
a
i
n
 
=
 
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
3
2
,
 
3
2
,
 
c
e
l
l
s
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
a
m
e
r
a
 
=
 
(
-
9
3
.
5
,
 
8
0
.
2
5
)
;
 
 
 
 
 
 
 
 
l
e
t
 
z
o
o
m
 
=
 
1
.
5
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
i
s
o
_
t
o
_
s
c
r
e
e
n
(
1
6
,
 
1
6
,
 
1
6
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
 
=
 
(
(
x
 
+
 
3
0
.
0
 
-
 
c
a
m
e
r
a
.
0
)
 
*
 
z
o
o
m
,
 
(
y
 
+
 
1
5
.
0
 
-
 
c
a
m
e
r
a
.
1
)
 
*
 
z
o
o
m
)
;
 
 
 
 
 
 
 
 
l
e
t
 
w
o
r
l
d
 
=
 
s
u
p
e
r
:
:
s
c
r
e
e
n
_
p
o
i
n
t
_
t
o
_
w
o
r
l
d
_
w
i
t
h
_
c
a
m
e
r
a
(
s
c
r
e
e
n
,
 
c
a
m
e
r
a
,
 
z
o
o
m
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
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
(
w
o
r
l
d
.
0
,
 
w
o
r
l
d
.
1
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
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
1
6
,
 
1
6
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
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
_
f
o
r
w
a
r
d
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
o
o
k
u
p
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
w
o
r
l
d
_
x
,
 
w
o
r
l
d
_
y
)
 
=
 
(
1
5
0
.
0
,
 
1
8
0
.
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
h
e
i
g
h
t
_
m
a
p
 
=
 
B
T
r
e
e
M
a
p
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
s
 
=
 
B
T
r
e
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
 
 
 
 
 
 
 
 
 
 
 
 
(
1
0
,
 
5
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
a
c
t
i
c
a
l
B
r
i
d
g
e
C
e
l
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
:
 
t
r
u
e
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
_
z
e
r
o
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
)
]
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
x
p
e
c
t
e
d
 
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
t
e
r
r
a
i
n
:
:
s
c
r
e
e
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
t
a
c
t
i
c
a
l
_
i
n
v
e
r
s
e
(
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
x
,
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
y
,
 
 
 
 
 
 
 
 
 
 
 
 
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
a
c
t
i
c
a
l
I
n
v
e
r
s
e
C
o
n
t
e
x
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
s
:
 
S
o
m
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
a
c
t
i
c
a
l
C
e
l
l
F
i
x
t
u
r
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
v
e
l
s
:
 
&
h
e
i
g
h
t
_
m
a
p
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
s
:
 
S
o
m
e
(
&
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
s
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
i
e
w
p
o
r
t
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
i
e
w
p
o
r
t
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
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
e
x
p
e
c
t
e
d
_
r
x
,
 
e
x
p
e
c
t
e
d
_
r
y
)
 
=
 
m
a
t
c
h
 
e
x
p
e
c
t
e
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
a
c
t
i
c
a
l
I
n
v
e
r
s
e
R
e
s
u
l
t
:
:
C
e
l
l
 
{
 
r
x
,
 
r
y
 
}
 
 
 
 
 
 
 
 
 
 
 
 
|
 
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
a
c
t
i
c
a
l
I
n
v
e
r
s
e
R
e
s
u
l
t
:
:
F
a
l
l
b
a
c
k
 
{
 
r
x
,
 
r
y
 
}
 
=
>
 
(
r
x
,
 
r
y
)
,
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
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
a
c
t
i
c
a
l
C
e
l
l
F
i
x
t
u
r
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
v
e
l
s
:
 
&
h
e
i
g
h
t
_
m
a
p
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
s
:
 
S
o
m
e
(
&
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
s
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
e
c
t
e
d
_
r
x
.
r
o
u
n
d
(
)
.
m
a
x
(
0
.
0
)
 
a
s
 
u
1
6
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
e
c
t
e
d
_
r
y
.
r
o
u
n
d
(
)
.
m
a
x
(
0
.
0
)
 
a
s
 
u
1
6
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
_
c
l
a
m
p
s
_
n
e
g
a
t
i
v
e
_
r
e
s
u
l
t
s
_
t
o
_
z
e
r
o
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
h
e
i
g
h
t
_
m
a
p
 
=
 
B
T
r
e
e
M
a
p
:
:
n
e
w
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
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
_
p
o
i
n
t
_
t
o
_
c
e
l
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
-
5
0
0
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
-
5
0
0
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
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
a
c
t
i
c
a
l
C
e
l
l
F
i
x
t
u
r
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
v
e
l
s
:
 
&
h
e
i
g
h
t
_
m
a
p
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
i
d
g
e
s
:
 
N
o
n
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
0
,
 
0
)
 
 
 
 
 
 
 
 
)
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
a
p
p
_
m
a
t
c
h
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
a
m
e
r
a
_
c
a
d
e
n
c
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
a
m
e
r
a
_
c
a
d
e
n
c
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
a
p
p
_
m
a
t
c
h
)
)
]
m
o
d
 
m
o
d
a
l
_
p
u
m
p
_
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
{
 
 
 
 
 
 
 
 
S
e
s
s
i
o
n
M
o
d
e
,
 
a
u
d
i
o
_
p
u
m
p
_
f
o
l
l
o
w
s
_
m
a
i
n
_
t
i
c
k
,
 
r
e
s
o
l
v
e
_
s
c
o
r
e
_
r
o
w
s
,
 
s
c
o
r
e
_
t
i
t
l
e
_
k
e
y
,
 
 
 
 
 
 
 
 
s
h
o
u
l
d
_
r
e
c
o
r
d
_
r
e
p
l
a
y
_
t
i
c
k
,
 
w
a
l
l
_
c
l
o
c
k
_
s
e
r
v
i
c
e
_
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
 
 
 
 
}
;
 
 
 
 
f
n
 
l
e
n
d
_
p
l
a
i
n
_
f
r
a
m
e
(
h
o
s
t
:
 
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
a
p
p
:
:
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
s
i
m
_
h
o
s
t
:
:
S
i
m
H
o
s
t
)
 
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
{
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
,
 
F
r
a
m
e
F
i
n
i
s
h
,
 
S
I
M
_
T
I
C
K
_
M
S
,
 
T
h
r
e
a
d
e
d
T
i
c
k
,
 
T
i
c
k
L
a
n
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
h
o
s
t
.
l
e
n
d
(
B
o
x
:
:
n
e
w
(
|
r
u
n
t
i
m
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
n
a
t
i
v
e
_
f
r
a
m
e
 
=
 
r
u
n
t
i
m
e
.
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
.
s
e
s
s
i
o
n
(
)
.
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
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
B
o
x
:
:
n
e
w
(
T
h
r
e
a
d
e
d
T
i
c
k
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
i
n
i
s
h
:
 
F
r
a
m
e
F
i
n
i
s
h
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
n
a
t
i
v
e
_
f
r
a
m
e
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
_
f
o
r
_
f
o
g
:
 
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
_
o
w
n
e
r
_
n
a
m
e
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
f
e
r
_
v
e
r
d
i
c
t
_
t
o
_
c
l
i
p
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
t
a
i
l
e
d
_
e
v
a
_
t
e
x
t
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
e
f
i
x
_
e
v
a
_
t
e
x
t
:
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
f
e
r
r
e
d
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
u
t
p
u
t
:
 
r
u
n
t
i
m
e
.
a
d
v
a
n
c
e
_
f
r
a
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
[
]
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
I
M
_
T
I
C
K
_
M
S
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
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
e
m
p
t
y
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
_
c
o
s
t
:
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
g
i
c
_
m
s
:
 
(
0
,
 
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
}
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
h
o
s
t
.
i
s
_
l
e
n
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
h
o
s
t
.
h
o
m
e
_
r
u
n
t
i
m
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
e
p
l
a
y
_
f
l
u
s
h
_
d
r
a
i
n
s
_
a
n
d
_
r
e
c
o
r
d
s
_
a
_
l
e
n
t
_
f
r
a
m
e
(
)
 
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
{
R
e
p
l
a
y
F
l
u
s
h
,
 
r
e
p
l
a
y
_
f
l
u
s
h
_
f
a
c
t
s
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
a
p
p
:
:
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
:
:
M
a
t
c
h
D
i
a
g
n
o
s
t
i
c
s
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
a
p
p
:
:
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
s
i
m
_
h
o
s
t
:
:
S
i
m
H
o
s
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
{
r
u
n
t
i
m
e
:
:
S
i
m
R
u
n
t
i
m
e
,
 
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
}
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
 
 
 
 
 
 
 
 
s
i
m
.
h
a
s
h
_
s
t
a
t
e
_
e
v
e
r
y
(
s
t
d
:
:
n
u
m
:
:
N
o
n
Z
e
r
o
U
6
4
:
:
M
I
N
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
u
n
t
i
m
e
 
=
 
S
i
m
R
u
n
t
i
m
e
:
:
f
r
o
m
_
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
(
s
i
m
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
d
i
a
g
n
o
s
t
i
c
s
 
=
 
M
a
t
c
h
D
i
a
g
n
o
s
t
i
c
s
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
 
r
e
p
l
a
y
 
=
 
d
i
a
g
n
o
s
t
i
c
s
.
g
e
t
_
o
r
_
b
e
g
i
n
_
r
e
p
l
a
y
(
&
r
u
n
t
i
m
e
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
 
h
o
s
t
 
=
 
S
i
m
H
o
s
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
;
 
 
 
 
 
 
 
 
h
o
s
t
.
i
n
s
t
a
l
l
(
S
o
m
e
(
r
u
n
t
i
m
e
)
)
;
 
 
 
 
 
 
 
 
l
e
n
d
_
p
l
a
i
n
_
f
r
a
m
e
(
&
m
u
t
 
h
o
s
t
)
;
 
 
 
 
 
 
 
 
l
e
t
 
R
e
p
l
a
y
F
l
u
s
h
:
:
S
e
a
l
e
d
(
t
i
c
k
)
 
=
 
r
e
p
l
a
y
_
f
l
u
s
h
_
f
a
c
t
s
(
&
m
u
t
 
h
o
s
t
,
 
S
o
m
e
(
r
e
p
l
a
y
)
,
 
f
a
l
s
e
,
 
f
a
l
s
e
)
 
 
 
 
 
 
 
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
a
n
i
c
!
(
"
a
n
 
o
f
f
l
i
n
e
 
f
r
a
m
e
 
d
o
e
s
 
n
o
t
 
h
a
n
d
 
o
f
f
 
t
o
 
t
h
e
 
n
e
t
w
o
r
k
 
q
u
e
u
e
"
)
;
 
 
 
 
 
 
 
 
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
h
o
s
t
.
i
s
_
l
e
n
t
(
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
u
n
t
i
m
e
 
=
 
h
o
s
t
.
h
o
m
e
_
r
u
n
t
i
m
e
(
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
i
c
k
,
 
1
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
u
n
t
i
m
e
.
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
.
s
e
s
s
i
o
n
(
)
.
t
i
c
k
(
)
,
 
t
i
c
k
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
e
p
l
a
y
.
t
i
c
k
s
.
l
e
n
(
)
,
 
1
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
e
p
l
a
y
.
t
i
c
k
s
[
0
]
.
t
i
c
k
,
 
t
i
c
k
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
e
p
l
a
y
.
t
i
c
k
s
[
0
]
.
s
t
a
t
e
_
h
a
s
h
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
r
u
n
t
i
m
e
.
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
.
s
t
a
t
e
_
h
a
s
h
(
)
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
 
 
 
 
#
[
i
g
n
o
r
e
 
=
 
"
s
l
o
w
;
 
v
e
r
i
f
i
e
s
 
a
 
l
e
n
t
 
f
r
a
m
e
'
s
 
f
l
u
s
h
e
d
 
r
e
p
l
a
y
 
a
g
a
i
n
s
t
 
r
e
t
a
i
l
 
a
s
s
e
t
s
"
]
 
 
 
 
f
n
 
f
l
u
s
h
i
n
g
_
l
e
n
t
_
f
r
a
m
e
_
v
e
r
i
f
i
e
s
_
i
t
s
_
c
o
m
p
l
e
t
e
d
_
r
e
p
l
a
y
(
)
 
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
{
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
R
e
p
l
a
y
F
l
u
s
h
,
 
S
I
M
_
T
I
C
K
_
M
S
,
 
T
i
c
k
L
a
n
e
,
 
r
e
c
o
r
d
_
r
e
p
l
a
y
_
f
r
a
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
p
l
a
y
_
f
l
u
s
h
_
f
a
c
t
s
,
 
 
 
 
 
 
 
 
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
a
p
p
:
:
m
a
t
c
h
_
d
i
a
g
n
o
s
t
i
c
s
:
:
M
a
t
c
h
D
i
a
g
n
o
s
t
i
c
s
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
a
p
p
:
:
m
a
t
c
h
_
r
u
n
t
i
m
e
:
:
s
i
m
_
h
o
s
t
:
:
S
i
m
H
o
s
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
m
a
p
:
:
s
o
u
r
c
e
:
:
t
e
s
t
_
s
u
p
p
o
r
t
:
:
T
e
s
t
D
i
r
e
c
t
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
s
i
m
:
:
r
e
p
l
a
y
:
:
{
R
e
p
l
a
y
L
o
g
,
 
R
e
p
l
a
y
R
u
n
n
e
r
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
b
o
o
t
s
t
r
a
p
:
:
M
a
t
c
h
L
a
u
n
c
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
 
 
 
 
 
 
 
 
c
o
n
s
t
 
M
A
P
:
 
&
s
t
r
 
=
 
"
X
M
P
0
3
T
4
.
M
A
P
"
;
 
 
 
 
 
 
 
 
l
e
t
 
(
r
e
t
a
i
l
,
 
_
)
 
=
 
 
 
 
 
 
 
 
 
 
 
 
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
e
t
a
i
l
_
i
n
i
_
f
i
x
t
u
r
e
:
:
r
e
t
a
i
l
_
a
s
s
e
t
s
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
r
e
t
a
i
l
 
R
A
2
_
D
I
R
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
a
u
n
c
h
 
=
 
c
r
a
t
e
:
:
h
e
a
d
l
e
s
s
_
s
c
e
n
a
r
i
o
:
:
b
a
t
t
l
e
_
s
e
s
s
i
o
n
(
 
 
 
 
 
 
 
 
 
 
 
 
M
A
P
,
 
 
 
 
 
 
 
 
 
 
 
 
&
[
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
k
i
r
m
i
s
h
_
l
a
u
n
c
h
:
:
L
a
u
n
c
h
C
o
u
n
t
r
y
:
:
R
u
s
s
i
a
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
k
i
r
m
i
s
h
_
l
a
u
n
c
h
:
:
A
i
D
i
f
f
i
c
u
l
t
y
:
:
N
o
r
m
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
)
]
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
c
e
n
e
 
=
 
c
r
a
t
e
:
:
h
e
a
d
l
e
s
s
_
s
c
e
n
a
r
i
o
:
:
l
o
a
d
_
w
i
t
h
_
l
a
u
n
c
h
_
a
n
d
_
i
n
i
(
 
 
 
 
 
 
 
 
 
 
 
 
&
r
e
t
a
i
l
,
 
 
 
 
 
 
 
 
 
 
 
 
M
A
P
,
 
 
 
 
 
 
 
 
 
 
 
 
7
3
,
 
 
 
 
 
 
 
 
 
 
 
 
M
a
t
c
h
L
a
u
n
c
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
(
l
a
u
n
c
h
.
c
l
o
n
e
(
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
 
s
i
m
 
=
 
&
m
u
t
 
s
c
e
n
e
.
r
u
n
t
i
m
e
.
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
;
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
t
a
r
g
e
t
_
s
c
a
n
s
(
)
;
 
 
 
 
 
 
 
 
s
i
m
.
p
r
e
s
e
n
t
_
e
f
f
e
c
t
_
a
n
i
m
s
(
)
;
 
 
 
 
 
 
 
 
s
i
m
.
s
l
e
e
p
_
i
d
l
e
_
o
b
j
e
c
t
s
_
i
n
_
m
a
t
c
h
(
)
;
 
 
 
 
 
 
 
 
s
i
m
.
h
a
s
h
_
s
t
a
t
e
_
e
v
e
r
y
(
s
t
d
:
:
n
u
m
:
:
N
o
n
Z
e
r
o
U
6
4
:
:
M
I
N
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
d
i
a
g
n
o
s
t
i
c
s
 
=
 
M
a
t
c
h
D
i
a
g
n
o
s
t
i
c
s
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
 
 
 
 
 
 
 
 
d
i
a
g
n
o
s
t
i
c
s
.
g
e
t
_
o
r
_
b
e
g
i
n
_
r
e
p
l
a
y
(
&
s
c
e
n
e
.
r
u
n
t
i
m
e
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
 
 
 
 
 
 
 
 
d
i
a
g
n
o
s
t
i
c
s
.
r
e
t
a
i
n
_
r
e
p
l
a
y
_
s
t
a
r
t
u
p
(
 
 
 
 
 
 
 
 
 
 
 
 
&
s
c
e
n
e
.
r
u
n
t
i
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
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
r
e
p
l
a
y
:
:
R
e
p
l
a
y
L
a
u
n
c
h
I
n
p
u
t
:
:
S
l
o
t
s
(
&
l
a
u
n
c
h
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
&
s
c
e
n
e
.
s
o
u
r
c
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
s
c
e
n
e
.
m
a
p
.
i
n
i
.
c
o
n
t
e
n
t
_
h
a
s
h
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
f
i
r
s
t
 
=
 
s
c
e
n
e
 
 
 
 
 
 
 
 
 
 
 
 
.
r
u
n
t
i
m
e
 
 
 
 
 
 
 
 
 
 
 
 
.
a
d
v
a
n
c
e
_
f
r
a
m
e
(
&
[
]
,
 
S
I
M
_
T
I
C
K
_
M
S
,
 
T
i
c
k
L
a
n
e
:
:
O
r
d
i
n
a
r
y
,
 
&
m
u
t
 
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
e
m
p
t
y
(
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
 
 
 
 
 
 
 
 
r
e
c
o
r
d
_
r
e
p
l
a
y
_
f
r
a
m
e
(
d
i
a
g
n
o
s
t
i
c
s
.
r
e
p
l
a
y
_
l
o
g
.
a
s
_
m
u
t
(
)
,
 
&
m
u
t
 
f
i
r
s
t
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
s
t
 
=
 
S
i
m
H
o
s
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
;
 
 
 
 
 
 
 
 
h
o
s
t
.
i
n
s
t
a
l
l
(
S
o
m
e
(
s
c
e
n
e
.
r
u
n
t
i
m
e
)
)
;
 
 
 
 
 
 
 
 
l
e
n
d
_
p
l
a
i
n
_
f
r
a
m
e
(
&
m
u
t
 
h
o
s
t
)
;
 
 
 
 
 
 
 
 
l
e
t
 
R
e
p
l
a
y
F
l
u
s
h
:
:
S
e
a
l
e
d
(
t
i
c
k
)
 
=
 
 
 
 
 
 
 
 
 
 
 
 
r
e
p
l
a
y
_
f
l
u
s
h
_
f
a
c
t
s
(
&
m
u
t
 
h
o
s
t
,
 
d
i
a
g
n
o
s
t
i
c
s
.
r
e
p
l
a
y
_
l
o
g
.
a
s
_
m
u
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
 
f
a
l
s
e
)
 
 
 
 
 
 
 
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
a
n
i
c
!
(
"
o
f
f
l
i
n
e
 
f
l
u
s
h
 
m
u
s
t
 
s
e
a
l
 
i
t
s
 
c
o
m
p
l
e
t
e
d
 
w
o
r
k
e
r
 
f
r
a
m
e
"
)
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
s
c
r
a
t
c
h
 
=
 
T
e
s
t
D
i
r
e
c
t
o
r
y
:
:
n
e
w
(
"
l
e
n
t
-
f
r
a
m
e
-
r
e
p
l
a
y
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
r
t
i
f
a
c
t
 
=
 
d
i
a
g
n
o
s
t
i
c
s
 
 
 
 
 
 
 
 
 
 
 
 
.
f
l
u
s
h
_
t
o
(
t
i
c
k
,
 
s
c
r
a
t
c
h
.
p
a
t
h
(
)
,
 
1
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
 
r
e
p
l
a
y
 
=
 
R
e
p
l
a
y
L
o
g
:
:
l
o
a
d
(
&
a
r
t
i
f
a
c
t
.
p
a
t
h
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
 
v
e
r
i
f
i
e
d
 
=
 
R
e
p
l
a
y
R
u
n
n
e
r
:
:
v
e
r
i
f
y
(
&
r
e
t
a
i
l
,
 
&
r
e
p
l
a
y
,
 
N
o
n
e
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
v
e
r
i
f
i
e
d
.
f
i
n
a
l
_
t
i
c
k
,
 
t
i
c
k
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
v
e
r
i
f
i
e
d
.
c
h
e
c
k
e
d
_
h
a
s
h
e
s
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
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
v
e
r
i
f
i
e
d
.
f
i
n
a
l
_
s
t
a
t
e
_
h
a
s
h
,
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
h
o
m
e
_
r
u
n
t
i
m
e
(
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
.
s
t
a
t
e
_
h
a
s
h
(
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
0
x
0
0
5
C
9
B
E
7
:
 
o
n
l
y
 
G
a
m
e
M
o
d
e
 
5
 
r
e
t
i
t
l
e
s
 
0
x
1
0
8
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
 
o
n
l
y
_
s
k
i
r
m
i
s
h
_
r
e
t
i
t
l
e
s
_
t
h
e
_
s
c
o
r
e
_
d
i
a
l
o
g
(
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
s
c
o
r
e
_
t
i
t
l
e
_
k
e
y
(
S
e
s
s
i
o
n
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
 
"
G
U
I
:
S
k
i
r
m
i
s
h
S
c
o
r
e
"
)
;
 
 
 
 
 
 
 
 
f
o
r
 
m
o
d
e
 
i
n
 
[
S
e
s
s
i
o
n
M
o
d
e
:
:
L
a
n
,
 
S
e
s
s
i
o
n
M
o
d
e
:
:
W
o
l
,
 
S
e
s
s
i
o
n
M
o
d
e
:
:
O
t
h
e
r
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
s
c
o
r
e
_
t
i
t
l
e
_
k
e
y
(
m
o
d
e
)
,
 
"
G
U
I
:
M
u
l
t
i
p
l
a
y
e
r
S
c
o
r
e
"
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
 
c
o
m
p
l
e
t
e
d
_
c
o
o
p
e
r
a
t
i
v
e
_
t
e
r
m
i
n
a
l
_
f
r
a
m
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
s
c
o
r
e
_
i
s
_
r
e
c
o
r
d
e
d
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
t
i
c
k
 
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
T
i
c
k
R
e
s
u
l
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
i
c
k
:
 
1
0
,
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
_
c
o
m
m
i
t
t
e
d
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
e
x
e
c
u
t
e
d
_
c
o
m
m
a
n
d
s
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
_
h
a
s
h
:
 
S
o
m
e
(
1
2
3
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
m
i
n
a
l
_
s
c
o
r
e
_
f
i
n
a
l
i
z
e
d
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
p
a
w
n
e
d
_
e
n
t
i
t
i
e
s
:
 
f
a
l
s
e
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
s
h
i
p
_
c
h
a
n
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
_
c
h
a
n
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
s
h
o
u
l
d
_
r
e
c
o
r
d
_
r
e
p
l
a
y
_
t
i
c
k
(
&
t
i
c
k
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
s
h
o
u
l
d
_
r
e
c
o
r
d
_
r
e
p
l
a
y
_
t
i
c
k
(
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
T
i
c
k
R
e
s
u
l
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
t
e
_
h
a
s
h
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
.
.
t
i
c
k
 
 
 
 
 
 
 
 
}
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
 
g
s
i
_
0
1
_
0
3
_
d
e
b
u
g
_
p
a
u
s
e
_
d
o
e
s
_
n
o
t
_
i
m
p
e
r
s
o
n
a
t
e
_
a
n
_
o
f
f
l
i
n
e
_
m
o
d
a
l
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
d
e
b
u
g
_
p
a
u
s
e
 
=
 
w
a
l
l
_
c
l
o
c
k
_
s
e
r
v
i
c
e
_
a
d
m
i
s
s
i
o
n
(
t
r
u
e
,
 
f
a
l
s
e
,
 
S
e
s
s
i
o
n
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
d
e
b
u
g
_
p
a
u
s
e
.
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
d
e
b
u
g
_
p
a
u
s
e
.
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
c
t
u
a
l
_
m
o
d
a
l
 
=
 
w
a
l
l
_
c
l
o
c
k
_
s
e
r
v
i
c
e
_
a
d
m
i
s
s
i
o
n
(
t
r
u
e
,
 
t
r
u
e
,
 
S
e
s
s
i
o
n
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
c
t
u
a
l
_
m
o
d
a
l
.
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
c
t
u
a
l
_
m
o
d
a
l
.
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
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
 
g
s
i
_
0
1
_
0
3
_
t
a
c
t
i
c
a
l
_
v
i
e
w
_
m
u
t
a
t
o
r
s
_
f
o
l
l
o
w
_
m
o
d
a
l
_
s
e
r
v
i
c
e
_
a
d
m
i
s
s
i
o
n
(
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
a
d
m
i
t
t
e
d
 
=
 
s
u
p
e
r
:
:
W
a
l
l
C
l
o
c
k
S
e
r
v
i
c
e
A
d
m
i
s
s
i
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
t
a
c
t
i
c
a
l
_
m
u
t
a
t
i
o
n
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
N
o
 
m
o
d
a
l
 
m
e
a
n
s
 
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
 
a
p
p
 
l
o
o
p
 
o
w
n
s
 
c
a
m
e
r
a
/
p
l
a
c
e
m
e
n
t
 
u
p
d
a
t
e
s
.
 
 
 
 
 
 
 
 
f
o
r
 
m
o
d
e
 
i
n
 
[
 
 
 
 
 
 
 
 
 
 
 
 
S
e
s
s
i
o
n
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
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
s
s
i
o
n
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
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
s
s
i
o
n
M
o
d
e
:
:
L
a
n
,
 
 
 
 
 
 
 
 
 
 
 
 
S
e
s
s
i
o
n
M
o
d
e
:
:
W
o
l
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
w
a
l
l
_
c
l
o
c
k
_
s
e
r
v
i
c
e
_
a
d
m
i
s
s
i
o
n
(
f
a
l
s
e
,
 
f
a
l
s
e
,
 
m
o
d
e
)
,
 
a
d
m
i
t
t
e
d
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
a
c
t
i
v
e
 
o
f
f
l
i
n
e
 
M
e
n
u
,
 
A
b
o
r
t
 
a
n
d
 
O
p
t
i
o
n
s
 
c
a
l
l
e
r
s
 
a
l
l
 
e
n
t
e
r
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
s
e
r
v
i
c
e
-
o
n
l
y
 
r
e
t
u
r
n
:
 
t
h
e
i
r
 
f
r
o
z
e
n
 
b
a
t
t
l
e
f
i
e
l
d
 
c
a
n
n
o
t
 
p
a
n
 
o
r
 
r
e
b
u
i
l
d
 
a
 
 
 
 
 
 
 
 
/
/
 
p
l
a
c
e
m
e
n
t
 
p
r
e
v
i
e
w
 
u
n
d
e
r
n
e
a
t
h
 
t
h
e
 
d
i
a
l
o
g
.
 
 
 
 
 
 
 
 
f
o
r
 
m
o
d
e
 
i
n
 
[
S
e
s
s
i
o
n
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
,
 
S
e
s
s
i
o
n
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
l
l
_
c
l
o
c
k
_
s
e
r
v
i
c
e
_
a
d
m
i
s
s
i
o
n
(
t
r
u
e
,
 
t
r
u
e
,
 
m
o
d
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
W
a
l
l
C
l
o
c
k
S
e
r
v
i
c
e
A
d
m
i
s
s
i
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
a
c
t
i
c
a
l
_
m
u
t
a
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
A
 
n
e
t
w
o
r
k
 
m
a
t
c
h
 
k
e
e
p
s
 
r
u
n
n
i
n
g
 
b
e
h
i
n
d
 
t
h
e
 
m
o
d
a
l
.
 
 
 
 
 
 
 
 
f
o
r
 
m
o
d
e
 
i
n
 
[
S
e
s
s
i
o
n
M
o
d
e
:
:
L
a
n
,
 
S
e
s
s
i
o
n
M
o
d
e
:
:
W
o
l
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
w
a
l
l
_
c
l
o
c
k
_
s
e
r
v
i
c
e
_
a
d
m
i
s
s
i
o
n
(
t
r
u
e
,
 
t
r
u
e
,
 
m
o
d
e
)
,
 
a
d
m
i
t
t
e
d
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
 
o
f
f
l
i
n
e
_
m
a
t
c
h
e
s
_
l
e
a
v
e
_
t
h
e
_
a
u
d
i
o
_
p
u
m
p
_
t
o
_
m
a
i
n
_
t
i
c
k
(
)
 
{
 
 
 
 
 
 
 
 
/
/
 
g
_
G
a
m
e
M
o
d
e
 
0
 
a
n
d
 
5
 
o
n
l
y
:
 
M
a
i
n
:
:
T
h
r
o
t
t
l
e
F
r
a
m
e
 
0
x
0
0
5
5
E
1
6
0
 
o
n
l
y
 
s
l
e
e
p
s
.
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
a
u
d
i
o
_
p
u
m
p
_
f
o
l
l
o
w
s
_
m
a
i
n
_
t
i
c
k
(
 
 
 
 
 
 
 
 
 
 
 
 
S
e
s
s
i
o
n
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
,
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
 
 
 
 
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
a
u
d
i
o
_
p
u
m
p
_
f
o
l
l
o
w
s
_
m
a
i
n
_
t
i
c
k
(
 
 
 
 
 
 
 
 
 
 
 
 
S
e
s
s
i
o
n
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
,
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
 
 
 
 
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
u
d
i
o
_
p
u
m
p
_
f
o
l
l
o
w
s
_
m
a
i
n
_
t
i
c
k
(
S
e
s
s
i
o
n
M
o
d
e
:
:
L
a
n
,
 
t
r
u
e
,
 
f
a
l
s
e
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
u
d
i
o
_
p
u
m
p
_
f
o
l
l
o
w
s
_
m
a
i
n
_
t
i
c
k
(
 
 
 
 
 
 
 
 
 
 
 
 
S
e
s
s
i
o
n
M
o
d
e
:
:
O
t
h
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
i
n
-
g
a
m
e
 
m
e
n
u
'
s
 
m
o
d
a
l
 
p
u
m
p
 
0
x
0
0
6
2
3
1
2
0
 
s
e
r
v
i
c
e
s
 
i
t
s
 
o
w
n
 
p
a
s
s
e
s
.
 
 
 
 
 
 
 
 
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
u
d
i
o
_
p
u
m
p
_
f
o
l
l
o
w
s
_
m
a
i
n
_
t
i
c
k
(
 
 
 
 
 
 
 
 
 
 
 
 
S
e
s
s
i
o
n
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
,
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
 
 
 
 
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
e
t
a
i
l
_
s
c
o
r
e
_
r
o
w
_
c
o
l
o
u
r
s
_
m
a
t
c
h
_
t
h
e
_
r
e
t
a
i
l
_
s
t
i
l
l
(
)
 
{
 
 
 
 
 
 
 
 
/
/
 
R
e
t
a
i
l
 
s
t
i
l
l
 
a
t
 
8
0
0
x
6
0
0
:
 
t
h
e
 
E
a
s
y
 
A
I
 
(
D
a
r
k
R
e
d
)
 
a
n
d
 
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
 
 
 
 
 
 
 
 
/
/
 
(
D
a
r
k
B
l
u
e
,
 
C
o
l
o
r
=
2
)
 
r
o
w
s
,
 
i
n
 
R
G
B
5
6
5
 
u
n
i
t
s
.
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
r
u
l
e
s
)
 
=
 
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
e
t
a
i
l
_
i
n
i
_
f
i
x
t
u
r
e
:
:
r
e
t
a
i
l
_
i
n
i
(
"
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
"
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
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
s
c
h
e
m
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
r
u
l
e
s
:
:
c
o
l
o
r
_
s
c
h
e
m
e
:
:
p
a
r
s
e
_
c
o
l
o
r
_
s
c
h
e
m
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
u
n
i
t
s
)
 
i
n
 
[
(
"
D
a
r
k
R
e
d
"
,
 
[
3
1
,
 
6
,
 
3
]
)
,
 
(
"
D
a
r
k
B
l
u
e
"
,
 
[
4
,
 
2
6
,
 
2
6
]
)
]
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
e
n
t
r
y
 
=
 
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
c
o
l
o
r
_
s
c
h
e
m
e
:
:
s
c
h
e
m
e
_
e
n
t
r
y
_
b
y
_
n
a
m
e
(
&
s
c
h
e
m
e
s
,
 
n
a
m
e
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
 
p
a
n
i
c
!
(
"
[
C
o
l
o
r
s
]
 
{
n
a
m
e
}
"
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
g
b
 
=
 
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
h
o
u
s
e
_
c
o
l
o
r
s
:
:
h
o
u
s
e
_
t
e
x
t
_
r
g
b
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
c
h
e
m
e
s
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
h
o
u
s
e
_
c
o
l
o
r
s
:
:
H
o
u
s
e
C
o
l
o
r
I
n
d
e
x
(
e
n
t
r
y
 
a
s
 
u
8
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
[
r
g
b
[
0
]
 
>
>
 
3
,
 
r
g
b
[
1
]
 
>
>
 
2
,
 
r
g
b
[
2
]
 
>
>
 
3
]
,
 
u
n
i
t
s
,
 
"
{
n
a
m
e
}
"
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
 
s
c
o
r
e
_
r
o
w
s
_
f
o
l
l
o
w
_
t
h
e
_
h
o
u
s
e
s
_
n
a
m
e
s
_
c
o
l
o
u
r
s
_
a
n
d
_
t
h
e
_
n
a
t
i
v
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
;
 
 
 
 
 
 
 
 
/
/
 
R
e
t
a
i
l
 
s
t
i
l
l
:
 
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
 
(
D
a
r
k
B
l
u
e
)
 
a
n
d
 
o
n
e
 
E
a
s
y
 
A
I
 
(
D
a
r
k
R
e
d
)
,
 
 
 
 
 
 
 
 
/
/
 
b
o
t
h
 
a
t
 
s
c
o
r
e
 
0
;
 
t
h
e
 
d
i
a
l
o
g
 
l
i
s
t
s
 
"
C
o
m
p
u
t
e
r
"
 
f
i
r
s
t
.
 
 
 
 
 
 
 
 
l
e
t
 
s
c
h
e
m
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
r
u
l
e
s
:
:
c
o
l
o
r
_
s
c
h
e
m
e
:
:
p
a
r
s
e
_
c
o
l
o
r
_
s
c
h
e
m
e
s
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
C
o
l
o
r
s
]
\
n
D
a
r
k
R
e
d
=
0
,
2
3
0
,
2
5
5
\
n
D
a
r
k
B
l
u
e
=
1
5
3
,
2
1
4
,
2
1
2
\
n
"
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
w
i
t
h
_
s
e
e
d
(
1
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
l
a
y
e
r
 
=
 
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
P
l
a
y
e
r
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
o
m
p
u
t
e
r
 
=
 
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
C
o
m
p
u
t
e
r
1
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
p
l
a
y
e
r
_
h
o
u
s
e
 
=
 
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
p
l
a
y
e
r
,
 
0
,
 
N
o
n
e
,
 
t
r
u
e
,
 
0
,
 
1
0
)
;
 
 
 
 
 
 
 
 
p
l
a
y
e
r
_
h
o
u
s
e
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
_
u
i
_
n
a
m
e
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
U
i
N
a
m
e
:
:
h
a
n
d
l
e
(
"
[
N
e
w
 
P
l
a
y
e
r
]
"
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
o
m
p
u
t
e
r
_
h
o
u
s
e
 
=
 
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
c
o
m
p
u
t
e
r
,
 
1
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
)
;
 
 
 
 
 
 
 
 
c
o
m
p
u
t
e
r
_
h
o
u
s
e
.
s
e
t
_
u
i
_
n
a
m
e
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
U
i
N
a
m
e
:
:
C
o
m
p
u
t
e
r
)
;
 
 
 
 
 
 
 
 
s
i
m
.
h
o
u
s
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
r
e
g
i
s
t
e
r
(
p
l
a
y
e
r
_
h
o
u
s
e
)
;
 
 
 
 
 
 
 
 
s
i
m
.
h
o
u
s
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
o
m
p
u
t
e
r
_
h
o
u
s
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
o
w
 
=
 
|
o
w
n
e
r
,
 
l
o
s
s
e
s
|
 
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
o
r
e
:
:
T
e
r
m
i
n
a
l
S
c
o
r
e
R
o
w
S
n
a
p
s
h
o
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
w
n
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
u
n
t
r
y
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
s
u
r
v
i
v
e
d
:
 
o
w
n
e
r
 
=
=
 
c
o
m
p
u
t
e
r
,
 
 
 
 
 
 
 
 
 
 
 
 
k
i
l
l
s
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
l
o
s
s
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
t
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
r
a
w
_
s
c
o
r
e
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
s
c
o
r
e
:
 
0
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
s
n
a
p
s
h
o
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
s
c
o
r
e
:
:
T
e
r
m
i
n
a
l
S
c
o
r
e
S
n
a
p
s
h
o
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
o
w
s
:
 
v
e
c
!
[
r
o
w
(
p
l
a
y
e
r
,
 
1
5
)
,
 
r
o
w
(
c
o
m
p
u
t
e
r
,
 
0
)
]
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
c
o
l
o
r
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
C
o
l
o
r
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
P
l
a
y
e
r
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
h
o
u
s
e
_
c
o
l
o
r
s
:
:
H
o
u
s
e
C
o
l
o
r
I
n
d
e
x
(
1
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
C
o
m
p
u
t
e
r
1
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
h
o
u
s
e
_
c
o
l
o
r
s
:
:
H
o
u
s
e
C
o
l
o
r
I
n
d
e
x
(
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
]
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
o
w
s
 
=
 
r
e
s
o
l
v
e
_
s
c
o
r
e
_
r
o
w
s
(
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
n
a
p
s
h
o
t
,
 
 
 
 
 
 
 
 
 
 
 
 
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
h
o
u
s
e
_
u
i
:
:
H
o
u
s
e
U
i
S
o
u
r
c
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
s
f
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
m
p
u
t
e
r
:
 
"
C
o
m
p
u
t
e
r
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
c
h
e
m
e
s
:
 
&
s
c
h
e
m
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
l
o
r
s
:
 
&
c
o
l
o
r
s
,
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
|
_
|
 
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
 
s
h
o
w
n
:
 
V
e
c
<
(
&
s
t
r
,
 
[
u
8
;
 
3
]
,
 
u
3
2
)
>
 
=
 
r
o
w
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
r
o
w
|
 
(
r
o
w
.
n
a
m
e
.
a
s
_
s
t
r
(
)
,
 
r
o
w
.
r
g
b
,
 
r
o
w
.
l
o
s
s
e
s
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
h
o
w
n
,
 
 
 
 
 
 
 
 
 
 
 
 
[
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
"
C
o
m
p
u
t
e
r
"
,
 
[
2
5
5
,
 
2
5
,
 
2
5
]
,
 
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
"
[
N
e
w
 
P
l
a
y
e
r
]
"
,
 
[
3
4
,
 
1
0
5
,
 
2
1
2
]
,
 
1
5
)
 
 
 
 
 
 
 
 
 
 
 
 
]
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
H
o
u
s
e
 
s
t
i
l
l
 
h
o
l
d
i
n
g
 
i
t
s
 
t
y
p
e
'
s
 
U
I
N
a
m
e
 
s
h
o
w
s
 
i
t
s
 
c
o
u
n
t
r
y
,
 
e
l
s
e
 
 
 
 
 
 
 
 
/
/
 
i
t
s
 
H
o
u
s
e
 
n
a
m
e
.
 
 
 
 
 
 
 
 
s
i
m
.
h
o
u
s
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
g
e
t
_
m
u
t
(
&
p
l
a
y
e
r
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
s
e
t
_
u
i
_
n
a
m
e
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
U
i
N
a
m
e
:
:
T
y
p
e
N
a
m
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
o
w
s
 
=
 
r
e
s
o
l
v
e
_
s
c
o
r
e
_
r
o
w
s
(
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
n
a
p
s
h
o
t
,
 
 
 
 
 
 
 
 
 
 
 
 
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
h
o
u
s
e
_
u
i
:
:
H
o
u
s
e
U
i
S
o
u
r
c
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
s
f
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
m
p
u
t
e
r
:
 
"
C
o
m
p
u
t
e
r
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
c
h
e
m
e
s
:
 
&
s
c
h
e
m
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
l
o
r
s
:
 
&
c
o
l
o
r
s
,
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
|
_
|
 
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
_
e
q
!
(
r
o
w
s
[
1
]
.
n
a
m
e
,
 
"
P
l
a
y
e
r
"
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
m
a
p
 
`
U
I
N
a
m
e
=
`
 
k
e
y
 
r
e
s
o
l
v
e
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
t
r
i
n
g
 
t
a
b
l
e
,
 
t
h
e
n
 
t
h
e
 
 
 
 
 
 
 
 
/
/
 
f
i
e
l
d
 
k
e
e
p
s
 
2
0
 
c
h
a
r
a
c
t
e
r
s
 
(
5
0
0
C
D
7
.
.
5
0
0
C
E
C
)
.
 
 
 
 
 
 
 
 
s
i
m
.
h
o
u
s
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
g
e
t
_
m
u
t
(
&
p
l
a
y
e
r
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
s
e
t
_
u
i
_
n
a
m
e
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
U
i
N
a
m
e
:
:
C
s
f
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
N
a
m
e
:
A
V
e
r
y
L
o
n
g
H
o
u
s
e
U
i
N
a
m
e
K
e
y
"
.
i
n
t
o
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
o
w
s
 
=
 
r
e
s
o
l
v
e
_
s
c
o
r
e
_
r
o
w
s
(
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
n
a
p
s
h
o
t
,
 
 
 
 
 
 
 
 
 
 
 
 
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
h
o
u
s
e
_
u
i
:
:
H
o
u
s
e
U
i
S
o
u
r
c
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
s
f
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
m
p
u
t
e
r
:
 
"
C
o
m
p
u
t
e
r
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
c
h
e
m
e
s
:
 
&
s
c
h
e
m
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
l
o
r
s
:
 
&
c
o
l
o
r
s
,
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
|
_
|
 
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
_
e
q
!
(
r
o
w
s
[
1
]
.
n
a
m
e
,
 
"
N
a
m
e
:
A
V
e
r
y
L
o
n
g
H
o
u
s
e
U
"
)
;
 
 
 
 
}
}