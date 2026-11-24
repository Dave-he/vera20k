/
/
!
 
M
a
s
t
e
r
 
g
a
m
e
 
d
a
t
a
 
c
o
n
t
a
i
n
e
r
 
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
 
r
u
l
e
s
.
i
n
i
.
/
/
!
/
/
!
 
R
u
l
e
S
e
t
 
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
 
s
o
u
r
c
e
 
o
f
 
t
r
u
t
h
 
f
o
r
 
a
l
l
 
g
a
m
e
 
o
b
j
e
c
t
 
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
.
/
/
!
 
I
t
 
p
a
r
s
e
s
 
t
h
e
 
t
y
p
e
 
r
e
g
i
s
t
r
i
e
s
 
(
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
,
 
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
,
 
e
t
c
.
)
,
/
/
!
 
t
h
e
n
 
l
o
a
d
s
 
e
a
c
h
 
r
e
f
e
r
e
n
c
e
d
 
o
b
j
e
c
t
'
s
 
s
e
c
t
i
o
n
 
i
n
t
o
 
t
y
p
e
d
 
s
t
r
u
c
t
s
.
 
E
v
e
r
y
 
n
a
t
i
v
e
/
/
!
 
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
 
w
e
a
p
o
n
 
a
n
d
 
w
a
r
h
e
a
d
 
i
s
 
a
l
s
o
 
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
 
i
n
c
l
u
d
i
n
g
 
r
e
t
a
i
n
e
d
 
t
y
p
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
 
L
o
a
d
i
n
g
 
s
t
r
a
t
e
g
y
/
/
!
 
1
.
 
P
a
r
s
e
 
t
y
p
e
 
r
e
g
i
s
t
r
i
e
s
 
→
 
c
o
l
l
e
c
t
 
a
l
l
 
o
b
j
e
c
t
 
I
D
s
 
p
e
r
 
c
a
t
e
g
o
r
y
/
/
!
 
2
.
 
F
o
r
 
e
a
c
h
 
I
D
,
 
l
o
o
k
 
u
p
 
i
t
s
 
[
I
D
]
 
s
e
c
t
i
o
n
 
→
 
p
a
r
s
e
 
i
n
t
o
 
O
b
j
e
c
t
T
y
p
e
/
/
!
 
3
.
 
S
e
e
d
 
w
e
a
p
o
n
/
w
a
r
h
e
a
d
 
c
l
o
s
u
r
e
 
f
r
o
m
 
n
a
t
i
v
e
 
r
e
g
i
s
t
r
i
e
s
 
a
n
d
 
o
b
j
e
c
t
 
r
e
f
e
r
e
n
c
e
s
/
/
!
 
4
.
 
P
a
r
s
e
 
t
h
o
s
e
 
b
o
d
i
e
s
 
a
n
d
 
i
n
s
t
a
l
l
 
r
e
t
a
i
n
e
d
 
t
y
p
e
d
-
r
e
a
d
e
r
 
r
e
s
u
l
t
s
/
/
!
 
5
.
 
L
o
g
 
s
u
m
m
a
r
y
 
c
o
u
n
t
s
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
 
r
u
l
e
s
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
 
r
u
l
e
s
/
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
,
 
r
u
l
e
s
/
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
,
/
/
!
 
 
 
r
u
l
e
s
/
w
e
a
p
o
n
_
t
y
p
e
,
 
r
u
l
e
s
/
w
a
r
h
e
a
d
_
t
y
p
e
.
/
/
!
 
-
 
N
o
 
d
e
p
e
n
d
e
n
c
i
e
s
 
o
n
 
s
i
m
/
,
 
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
 
e
t
c
.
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
{
B
T
r
e
e
M
a
p
,
 
B
T
r
e
e
S
e
t
,
 
H
a
s
h
M
a
p
,
 
H
a
s
h
S
e
t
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
h
a
s
h
:
:
H
a
s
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
r
u
l
e
s
:
:
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
s
:
:
G
e
n
e
r
i
c
P
r
e
r
e
q
u
i
s
i
t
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
r
u
l
e
s
:
:
c
o
m
b
a
t
_
d
a
m
a
g
e
:
:
C
o
m
b
a
t
D
a
m
a
g
e
D
e
f
a
u
l
t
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
r
u
l
e
s
:
:
c
r
a
t
e
_
r
u
l
e
s
:
:
C
r
a
t
e
R
u
l
e
s
;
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
e
r
r
o
r
:
:
R
u
l
e
s
E
r
r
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
{
I
n
i
F
i
l
e
,
 
I
n
i
S
e
c
t
i
o
n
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
m
i
s
s
i
o
n
_
d
a
t
a
:
:
M
i
s
s
i
o
n
C
o
n
t
r
o
l
;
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
n
a
t
i
v
e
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
:
:
R
u
l
e
s
L
a
y
e
r
S
t
a
c
k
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
n
a
t
i
v
e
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
:
:
{
C
o
u
n
t
r
y
V
e
t
e
r
a
n
c
y
S
t
a
t
e
,
 
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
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
{
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
O
b
j
e
c
t
T
y
p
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
r
u
l
e
s
:
:
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
:
:
{
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
,
 
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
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
r
u
l
e
s
:
:
p
a
r
t
i
c
l
e
_
t
y
p
e
:
:
P
a
r
t
i
c
l
e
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
r
u
l
e
s
:
:
p
r
e
r
e
q
u
i
s
i
t
e
:
:
P
r
e
r
e
q
u
i
s
i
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
r
u
l
e
s
:
:
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
:
:
P
r
o
j
e
c
t
i
l
e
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
r
u
l
e
s
:
:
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
_
c
o
n
f
i
g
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
C
o
n
f
i
g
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
s
m
u
d
g
e
_
t
y
p
e
:
:
S
m
u
d
g
e
T
y
p
e
R
e
g
i
s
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
r
u
l
e
s
:
:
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
t
y
p
e
:
:
S
u
p
e
r
W
e
a
p
o
n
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
T
e
r
r
a
i
n
R
u
l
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
r
u
l
e
s
:
:
t
i
b
e
r
i
u
m
_
t
y
p
e
:
:
T
i
b
e
r
i
u
m
T
y
p
e
R
e
g
i
s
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
r
u
l
e
s
:
:
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
:
:
{
V
o
x
e
l
A
n
i
m
T
y
p
e
,
 
V
o
x
e
l
A
n
i
m
T
y
p
e
I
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
r
u
l
e
s
:
:
w
a
r
h
e
a
d
_
t
y
p
e
:
:
W
a
r
h
e
a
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
r
u
l
e
s
:
:
w
e
a
p
o
n
_
t
y
p
e
:
:
W
e
a
p
o
n
T
y
p
e
;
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
l
o
o
k
u
p
_
h
a
s
h
:
:
L
o
o
k
u
p
M
a
p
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
,
 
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
}
;
m
o
d
 
a
s
s
e
t
s
;
m
o
d
 
c
o
n
f
i
g
_
h
a
s
h
;
m
o
d
 
c
o
u
n
t
r
y
_
s
i
d
e
;
m
o
d
 
e
x
t
e
n
s
i
o
n
s
;
m
o
d
 
g
e
n
e
r
a
l
;
m
o
d
 
l
o
a
d
i
n
g
;
m
o
d
 
l
o
o
k
u
p
;
m
o
d
 
s
e
c
t
i
o
n
s
;
m
o
d
 
s
o
u
n
d
_
n
a
m
e
s
;
p
u
b
 
u
s
e
 
g
e
n
e
r
a
l
:
:
G
e
n
e
r
a
l
R
u
l
e
s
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
 
u
s
e
 
g
e
n
e
r
a
l
:
:
{
 
 
 
 
D
E
F
A
U
L
T
_
A
M
B
I
E
N
T
_
C
H
A
N
G
E
_
R
A
T
E
,
 
D
E
F
A
U
L
T
_
A
M
B
I
E
N
T
_
C
H
A
N
G
E
_
S
T
E
P
,
 
D
E
F
A
U
L
T
_
M
A
X
I
M
U
M
_
C
H
E
E
R
_
R
A
T
E
,
 
 
 
 
D
E
F
A
U
L
T
_
S
U
R
V
I
V
O
R
_
D
I
V
I
S
O
R
S
,
 
a
m
b
i
e
n
t
_
c
h
a
n
g
e
_
t
e
r
m
s
,
 
d
e
f
a
u
l
t
_
f
o
g
_
r
a
t
e
,
 
d
e
f
a
u
l
t
_
s
h
r
o
u
d
_
r
a
t
e
,
 
 
 
 
r
e
a
d
_
c
l
i
f
f
_
b
a
c
k
_
i
m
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
}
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
 
u
s
e
 
g
e
n
e
r
a
l
:
:
{
D
E
F
A
U
L
T
_
M
I
S
S
I
N
G
_
C
A
M
E
O
,
 
d
e
f
a
u
l
t
_
m
i
s
s
i
n
g
_
c
a
m
e
o
}
;
p
u
b
 
u
s
e
 
s
e
c
t
i
o
n
s
:
:
{
 
 
 
 
B
r
i
d
g
e
R
u
l
e
s
,
 
D
e
t
a
i
l
R
u
l
e
s
,
 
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
R
u
l
e
s
,
 
E
l
e
v
a
t
i
o
n
M
o
d
e
l
,
 
G
a
r
r
i
s
o
n
R
u
l
e
s
,
 
G
e
n
e
r
a
l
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
,
 
 
 
 
P
a
r
a
d
r
o
p
L
i
s
t
,
 
P
r
i
s
m
S
u
p
p
o
r
t
R
u
l
e
s
,
 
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
R
u
l
e
s
,
 
R
a
d
i
a
t
i
o
n
R
u
l
e
s
,
}
;
p
u
b
 
u
s
e
 
s
o
u
n
d
_
n
a
m
e
s
:
:
{
S
o
u
n
d
N
a
m
e
,
 
S
o
u
n
d
N
a
m
e
I
d
,
 
S
o
u
n
d
N
a
m
e
s
}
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
e
s
t
 
b
u
i
l
d
s
 
o
n
l
y
:
 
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
 
[
`
R
u
l
e
S
e
t
:
:
o
b
j
e
c
t
`
]
 
c
a
l
l
s
,
 
f
o
r
 
c
h
e
c
k
s
 
 
 
 
/
/
/
 
o
f
 
w
h
a
t
 
a
 
d
r
a
w
 
l
o
o
k
s
 
u
p
 
b
y
 
n
a
m
e
 
(
[
`
R
u
l
e
S
e
t
:
:
t
y
p
e
_
n
a
m
e
_
l
o
o
k
u
p
s
`
]
)
.
 
T
h
e
 
 
 
 
/
/
/
 
b
o
u
n
d
 
h
a
n
d
l
e
'
s
 
d
e
b
u
g
 
c
r
o
s
s
-
c
h
e
c
k
 
c
a
l
l
s
 
`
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
`
 
a
n
d
 
i
s
 
n
o
t
 
c
o
u
n
t
e
d
.
 
 
 
 
s
t
a
t
i
c
 
T
Y
P
E
_
N
A
M
E
_
L
O
O
K
U
P
S
:
 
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
 
 
 
 
/
/
/
 
T
e
s
t
 
b
u
i
l
d
s
 
o
n
l
y
:
 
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
 
u
p
p
e
r
c
a
s
e
 
c
o
p
i
e
s
 
o
f
 
a
 
t
y
p
e
 
n
a
m
e
 
m
a
d
e
 
 
 
 
/
/
/
 
t
o
 
l
o
o
k
 
i
t
 
u
p
 
(
[
`
u
p
p
e
r
_
n
a
m
e
_
k
e
y
`
]
,
 
[
`
R
u
l
e
S
e
t
:
:
n
a
m
e
_
k
e
y
_
c
o
p
i
e
s
`
]
)
.
 
 
 
 
s
t
a
t
i
c
 
N
A
M
E
_
K
E
Y
_
C
O
P
I
E
S
:
 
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
u
l
e
s
_
o
_
z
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
b
u
i
l
d
i
n
g
_
d
a
m
a
g
e
_
s
o
u
n
d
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
 
b
u
i
l
d
i
n
g
_
d
a
m
a
g
e
_
s
o
u
n
d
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
r
u
l
e
s
_
o
_
z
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
s
o
u
n
d
_
r
u
l
e
s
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
s
o
u
n
d
_
r
u
l
e
s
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
r
u
l
e
s
_
o
_
z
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
r
u
l
e
s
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
r
u
l
e
s
_
t
e
s
t
s
;
/
/
/
 
C
o
u
n
t
r
y
-
l
e
v
e
l
 
f
i
e
l
d
s
 
n
e
e
d
e
d
 
b
y
 
g
a
m
e
p
l
a
y
 
s
y
s
t
e
m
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
 
C
o
u
n
t
r
y
R
u
l
e
s
 
{
 
 
 
 
/
/
/
 
I
m
m
u
t
a
b
l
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
f
 
r
e
t
a
i
n
e
d
 
H
o
u
s
e
T
y
p
e
+
9
8
,
 
n
e
v
e
r
 
m
e
r
g
e
d
-
t
e
x
t
 
i
n
h
e
r
i
t
a
n
c
e
.
 
 
 
 
p
a
r
e
n
t
_
c
o
u
n
t
r
y
:
 
S
t
r
i
n
g
,
 
 
 
 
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
 
H
o
u
s
e
T
y
p
e
+
1
4
C
/
+
1
6
8
/
+
1
8
4
 
l
i
s
t
s
 
p
r
o
j
e
c
t
e
d
 
b
y
 
t
h
e
i
r
 
p
r
o
c
e
s
s
 
o
w
n
e
r
.
 
 
 
 
v
e
t
e
r
a
n
_
t
y
p
e
s
:
 
C
o
u
n
t
r
y
V
e
t
e
r
a
n
c
y
S
t
a
t
e
,
 
 
 
 
/
/
/
 
N
a
t
i
v
e
 
H
o
u
s
e
T
y
p
e
+
C
0
,
 
i
n
i
t
i
a
l
i
z
e
d
0
 
a
t
5
1
1
4
1
C
 
a
n
d
 
r
e
a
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
 
R
e
a
d
C
o
l
o
r
4
7
4
A
9
0
 
a
t
5
1
1
9
3
D
 
w
i
t
h
 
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
 
i
n
d
e
x
 
a
s
 
d
e
f
a
u
l
t
.
 
T
h
e
 
 
 
 
/
/
/
 
P
r
o
c
e
s
s
 
o
w
n
e
r
 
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
 
t
y
p
e
d
 
v
a
l
u
e
 
f
r
o
m
 
e
a
c
h
 
a
c
t
u
a
l
 
c
a
t
a
l
o
g
 
p
a
s
s
.
 
 
 
 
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
 
i
3
2
,
 
 
 
 
/
/
/
 
H
o
u
s
e
T
y
p
e
+
1
A
5
,
 
c
t
o
r
5
1
1
5
5
9
=
f
a
l
s
e
.
 
R
e
a
d
I
N
I
5
1
1
A
5
B
.
.
5
1
1
A
8
4
 
r
e
a
d
s
 
 
 
 
/
/
/
 
e
x
a
c
t
 
M
u
l
t
i
p
l
a
y
 
w
i
t
h
 
r
e
t
a
i
n
e
d
 
R
e
a
d
B
o
o
l
5
2
9
5
F
0
,
 
a
f
t
e
r
 
B
u
i
l
d
T
i
m
e
 
a
n
d
 
 
 
 
/
/
/
 
b
e
f
o
r
e
 
M
u
l
t
i
p
l
a
y
P
a
s
s
i
v
e
.
 
S
e
t
u
p
4
E
3
A
0
0
 
g
a
t
e
s
 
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
 
c
a
t
a
l
o
g
 
o
n
 
i
t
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
M
u
l
t
i
p
l
a
y
P
a
s
s
i
v
e
=
`
 
a
l
l
o
w
s
 
n
o
n
-
o
w
n
e
r
 
g
a
r
r
i
s
o
n
 
e
n
t
r
y
 
i
n
 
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
:
:
C
a
n
B
e
O
c
c
u
p
i
e
d
B
y
`
.
 
 
 
 
p
u
b
 
m
u
l
t
i
p
l
a
y
_
p
a
s
s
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
 
`
W
a
l
l
O
w
n
e
r
=
`
 
a
l
l
o
w
s
 
t
h
i
s
 
h
o
u
s
e
 
t
y
p
e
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
 
t
o
 
c
l
a
i
m
 
n
e
a
r
b
y
 
m
a
p
 
w
a
l
l
s
.
 
 
 
 
p
u
b
 
w
a
l
l
_
o
w
n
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
 
P
h
o
b
o
s
 
`
A
t
t
a
c
h
E
f
f
e
c
t
.
A
t
t
a
c
h
T
y
p
e
s
`
 
o
n
 
a
 
c
o
u
n
t
r
y
.
 
 
 
 
/
/
/
 
 
 
 
/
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
 
r
e
a
d
 
b
u
t
 
n
o
t
 
a
t
t
a
c
h
e
d
.
 
P
h
o
b
o
s
 
`
T
e
c
h
n
o
E
x
t
:
:
I
n
i
t
i
a
l
i
z
e
A
t
t
a
c
h
E
f
f
e
c
t
s
`
 
 
 
 
/
/
/
 
(
`
B
o
d
y
.
I
n
t
e
r
n
a
l
.
c
p
p
:
1
5
7
`
)
 
a
t
t
a
c
h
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
 
c
o
u
n
t
r
y
'
s
 
l
i
s
t
 
t
o
 
e
v
e
r
y
 
 
 
 
/
/
/
 
c
r
e
a
t
e
d
 
t
e
c
h
n
o
 
a
s
 
a
n
 
o
u
t
s
i
d
e
 
e
f
f
e
c
t
 
w
h
o
s
e
 
s
o
u
r
c
e
 
i
s
 
t
h
e
 
t
e
c
h
n
o
 
i
t
s
e
l
f
,
 
 
 
 
/
/
/
 
a
n
d
 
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
`
 
o
w
n
e
r
 
c
h
a
n
g
e
 
(
`
H
o
u
s
e
/
H
o
o
k
s
.
c
p
p
:
3
5
3
`
)
 
a
t
t
a
c
h
e
s
 
t
h
e
 
n
e
w
 
 
 
 
/
/
/
 
c
o
u
n
t
r
y
'
s
 
l
i
s
t
 
u
n
d
e
r
 
`
A
t
t
a
c
h
E
f
f
e
c
t
.
A
t
t
a
c
h
O
n
O
w
n
e
r
C
h
a
n
g
e
`
.
 
V
E
R
A
'
s
 
 
 
 
/
/
/
 
`
A
t
t
a
c
h
S
o
u
r
c
e
`
 
h
o
l
d
s
 
o
n
l
y
 
a
 
w
a
r
h
e
a
d
 
s
o
u
r
c
e
,
 
s
o
 
a
 
c
o
u
n
t
r
y
 
t
h
a
t
 
s
e
t
s
 
 
 
 
/
/
/
 
t
h
e
 
l
i
s
t
 
g
i
v
e
s
 
i
t
s
 
o
b
j
e
c
t
s
 
n
o
n
e
 
o
f
 
t
h
o
s
e
 
e
f
f
e
c
t
s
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
a
t
t
a
c
h
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
`
A
t
t
a
c
h
E
f
f
e
c
t
.
D
u
r
a
t
i
o
n
O
v
e
r
r
i
d
e
s
`
,
 
p
a
i
r
e
d
 
b
y
 
i
n
d
e
x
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
d
u
r
a
t
i
o
n
_
o
v
e
r
r
i
d
e
s
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
/
/
/
 
`
A
t
t
a
c
h
E
f
f
e
c
t
.
D
e
l
a
y
s
`
,
 
p
a
i
r
e
d
 
b
y
 
i
n
d
e
x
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
d
e
l
a
y
s
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
/
/
/
 
`
A
t
t
a
c
h
E
f
f
e
c
t
.
I
n
i
t
i
a
l
D
e
l
a
y
s
`
,
 
p
a
i
r
e
d
 
b
y
 
i
n
d
e
x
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
i
n
i
t
i
a
l
_
d
e
l
a
y
s
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
/
/
/
 
`
A
t
t
a
c
h
E
f
f
e
c
t
.
R
e
c
r
e
a
t
i
o
n
D
e
l
a
y
s
`
,
 
p
a
i
r
e
d
 
b
y
 
i
n
d
e
x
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
r
e
c
r
e
a
t
i
o
n
_
d
e
l
a
y
s
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
/
/
/
 
`
A
t
t
a
c
h
E
f
f
e
c
t
.
A
t
t
a
c
h
O
n
O
w
n
e
r
C
h
a
n
g
e
`
;
 
`
N
o
n
e
`
 
i
n
h
e
r
i
t
s
 
`
[
G
e
n
e
r
a
l
]
`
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
a
t
t
a
c
h
_
o
n
_
o
w
n
e
r
_
c
h
a
n
g
e
:
 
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
,
 
 
 
 
/
/
/
 
H
o
u
s
e
T
y
p
e
+
1
4
8
:
 
R
e
a
d
D
o
u
b
l
e
5
1
1
D
0
B
 
-
>
 
F
S
T
P
 
f
l
o
a
t
5
1
1
D
1
0
,
 
d
e
f
a
u
l
t
1
.
0
.
 
 
 
 
/
/
/
 
B
o
t
h
 
b
a
s
e
 
a
n
d
 
p
u
r
i
f
i
e
r
 
d
e
p
o
s
i
t
s
 
r
e
a
d
 
t
h
e
s
e
 
e
x
a
c
t
 
r
e
t
a
i
n
e
d
 
f
l
o
a
t
 
b
i
t
s
.
 
 
 
 
p
u
b
 
i
n
c
o
m
e
_
m
u
l
t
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
,
 
 
 
 
/
/
/
 
P
e
r
-
t
a
r
g
e
t
 
c
a
t
e
g
o
r
y
 
a
r
m
o
r
 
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
 
(
H
o
u
s
e
T
y
p
e
 
`
+
0
x
1
0
0
.
.
+
0
x
1
1
0
`
)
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
 
s
t
o
r
e
s
 
t
h
e
s
e
 
a
s
 
f
3
2
 
a
n
d
 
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
G
e
t
A
r
m
o
r
M
u
l
t
F
o
r
T
y
p
e
 
@
 
 
 
 
/
/
/
 
0
x
0
0
5
0
B
D
3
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
 
s
e
l
e
c
t
e
d
 
s
l
o
t
 
l
i
v
e
 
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
c
e
i
v
e
r
 
c
a
l
l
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
 
s
e
p
a
r
a
t
e
 
s
c
a
l
a
r
 
`
A
r
m
o
r
=
`
 
f
o
l
d
s
 
w
i
t
h
 
t
h
e
 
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
 
i
n
t
o
 
H
o
u
s
e
+
1
A
0
 
 
 
 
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
S
e
t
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
 
0
x
0
0
4
F
6
F
5
4
`
)
,
 
w
h
o
s
e
 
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
 
i
s
 
t
h
e
 
 
 
 
/
/
/
 
h
o
u
s
e
 
C
R
C
 
(
`
0
x
0
0
5
0
2
D
D
2
`
)
;
 
n
o
 
d
a
m
a
g
e
 
p
a
t
h
 
r
e
a
d
s
 
i
t
.
 
 
 
 
p
u
b
 
a
r
m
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
_
m
u
l
t
:
 
f
3
2
,
 
 
 
 
p
u
b
 
a
r
m
o
r
_
u
n
i
t
s
_
m
u
l
t
:
 
f
3
2
,
 
 
 
 
p
u
b
 
a
r
m
o
r
_
a
i
r
c
r
a
f
t
_
m
u
l
t
:
 
f
3
2
,
 
 
 
 
p
u
b
 
a
r
m
o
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
s
_
m
u
l
t
:
 
f
3
2
,
 
 
 
 
p
u
b
 
a
r
m
o
r
_
d
e
f
e
n
s
e
s
_
m
u
l
t
:
 
f
3
2
,
 
 
 
 
/
/
/
 
`
C
o
s
t
I
n
f
a
n
t
r
y
M
u
l
t
=
`
,
 
`
C
o
s
t
U
n
i
t
s
M
u
l
t
=
`
,
 
`
C
o
s
t
A
i
r
c
r
a
f
t
M
u
l
t
=
`
,
 
 
 
 
/
/
/
 
`
C
o
s
t
B
u
i
l
d
i
n
g
s
M
u
l
t
=
`
 
a
n
d
 
`
C
o
s
t
D
e
f
e
n
s
e
s
M
u
l
t
=
`
 
(
H
o
u
s
e
T
y
p
e
 
 
 
 
/
/
/
 
`
+
0
x
1
1
4
.
.
+
0
x
1
2
4
`
,
 
i
n
 
[
`
O
b
j
e
c
t
T
y
p
e
:
:
f
a
c
t
o
r
_
s
l
o
t
`
]
 
o
r
d
e
r
)
:
 
R
e
a
d
D
o
u
b
l
e
 
 
 
 
/
/
/
 
i
n
t
o
 
f
l
o
a
t
s
 
(
`
0
x
0
0
5
1
1
B
6
4
.
.
0
x
0
0
5
1
1
B
F
9
`
)
,
 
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
 
1
.
0
 
 
 
 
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
1
1
4
A
8
.
.
0
x
0
0
5
1
1
4
C
0
`
)
 
a
s
 
d
e
f
a
u
l
t
,
 
n
o
 
c
l
a
m
p
.
 
 
 
 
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
G
e
t
C
o
s
t
B
o
n
u
s
 
@
 
0
x
0
0
5
0
B
D
F
0
`
 
r
e
t
u
r
n
s
 
t
h
e
 
s
l
o
t
.
 
N
o
 
r
e
t
a
i
l
 
 
 
 
/
/
/
 
c
o
u
n
t
r
y
 
s
e
t
s
 
t
h
e
m
.
 
 
 
 
p
u
b
 
c
o
s
t
_
m
u
l
t
s
:
 
[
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
;
 
5
]
,
 
 
 
 
/
/
/
 
`
S
p
e
e
d
I
n
f
a
n
t
r
y
M
u
l
t
=
`
,
 
`
S
p
e
e
d
U
n
i
t
s
M
u
l
t
=
`
 
a
n
d
 
`
S
p
e
e
d
A
i
r
c
r
a
f
t
M
u
l
t
=
`
 
 
 
 
/
/
/
 
(
H
o
u
s
e
T
y
p
e
 
`
+
0
x
1
2
8
/
+
0
x
1
2
C
/
+
0
x
1
3
0
`
)
:
 
R
e
a
d
D
o
u
b
l
e
 
i
n
t
o
 
f
l
o
a
t
s
,
 
r
e
a
d
 
i
n
 
 
 
 
/
/
/
 
t
h
a
t
 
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
1
1
C
0
D
`
,
 
`
0
x
0
0
5
1
1
C
2
C
`
,
 
`
0
x
0
0
5
1
1
C
4
B
`
)
 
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
 
 
 
 
/
/
/
 
C
o
s
t
 
a
n
d
 
B
u
i
l
d
T
i
m
e
 
k
e
y
s
,
 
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
 
1
.
0
 
a
s
 
d
e
f
a
u
l
t
,
 
n
o
 
c
l
a
m
p
.
 
 
 
 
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
G
e
t
S
p
e
e
d
B
o
n
u
s
 
@
 
0
x
0
0
5
0
C
0
5
0
`
 
r
e
t
u
r
n
s
 
t
h
e
 
s
l
o
t
.
 
N
o
 
r
e
t
a
i
l
 
 
 
 
/
/
/
 
c
o
u
n
t
r
y
 
s
e
t
s
 
t
h
e
m
.
 
 
 
 
p
u
b
 
s
p
e
e
d
_
m
u
l
t
s
:
 
[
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
;
 
3
]
,
 
 
 
 
/
/
/
 
`
B
u
i
l
d
T
i
m
e
I
n
f
a
n
t
r
y
M
u
l
t
=
`
,
 
`
B
u
i
l
d
T
i
m
e
U
n
i
t
s
M
u
l
t
=
`
,
 
`
B
u
i
l
d
T
i
m
e
A
i
r
c
r
a
f
t
M
u
l
t
=
`
,
 
 
 
 
/
/
/
 
`
B
u
i
l
d
T
i
m
e
B
u
i
l
d
i
n
g
s
M
u
l
t
=
`
 
a
n
d
 
`
B
u
i
l
d
T
i
m
e
D
e
f
e
n
s
e
s
M
u
l
t
=
`
 
(
H
o
u
s
e
T
y
p
e
 
 
 
 
/
/
/
 
`
+
0
x
1
3
4
.
.
+
0
x
1
4
4
`
)
:
 
R
e
a
d
D
o
u
b
l
e
 
i
n
t
o
 
f
l
o
a
t
s
 
(
`
0
x
0
0
5
1
1
C
7
0
.
.
0
x
0
0
5
1
1
C
E
C
`
)
,
 
 
 
 
/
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
 
1
.
0
 
(
`
0
x
0
0
5
1
1
4
D
8
.
.
0
x
0
0
5
1
1
4
F
0
`
)
 
a
s
 
d
e
f
a
u
l
t
,
 
n
o
 
c
l
a
m
p
.
 
 
 
 
/
/
/
 
N
o
 
r
e
t
a
i
l
 
c
o
u
n
t
r
y
 
s
e
t
s
 
t
h
e
m
.
 
 
 
 
p
u
b
 
b
u
i
l
d
_
t
i
m
e
_
m
u
l
t
s
:
 
[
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
;
 
5
]
,
 
 
 
 
/
/
/
 
`
R
O
F
=
`
 
(
H
o
u
s
e
T
y
p
e
 
`
+
0
x
E
8
`
;
 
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
 
1
.
0
 
a
t
 
`
0
x
0
0
5
1
1
4
5
7
`
,
 
R
e
a
d
D
o
u
b
l
e
 
 
 
 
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
5
1
1
A
0
C
`
)
.
 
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
S
e
t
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
 
i
t
 
i
n
t
o
 
t
h
e
 
 
 
 
/
/
/
 
h
o
u
s
e
'
s
 
R
O
F
 
b
i
a
s
 
o
u
t
s
i
d
e
 
c
a
m
p
a
i
g
n
s
.
 
N
o
 
r
e
t
a
i
l
 
c
o
u
n
t
r
y
 
s
e
t
s
 
i
t
.
 
 
 
 
p
u
b
 
r
o
f
:
 
f
6
4
,
 
 
 
 
/
/
/
 
T
h
e
 
H
o
u
s
e
T
y
p
e
 
s
c
a
l
a
r
 
d
o
u
b
l
e
s
 
a
t
 
+
C
8
/
+
D
0
/
+
D
8
/
+
E
0
/
+
F
0
/
+
F
8
.
 
T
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
 
w
r
i
t
e
s
 
1
.
0
 
a
n
d
5
1
1
8
5
0
 
r
e
a
d
s
 
w
i
t
h
 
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
 
f
i
e
l
d
 
a
s
 
i
t
s
 
 
 
 
/
/
/
 
d
e
f
a
u
l
t
.
 
S
e
t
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
 
u
s
e
s
 
t
h
e
m
 
o
n
l
y
 
o
u
t
s
i
d
e
 
G
a
m
e
M
o
d
e
 
z
e
r
o
.
 
 
 
 
p
u
b
 
f
i
r
e
p
o
w
e
r
:
 
f
6
4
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
s
p
e
e
d
:
 
f
6
4
,
 
 
 
 
p
u
b
 
a
i
r
_
s
p
e
e
d
:
 
f
6
4
,
 
 
 
 
p
u
b
 
a
r
m
o
r
:
 
f
6
4
,
 
 
 
 
p
u
b
 
c
o
s
t
:
 
f
6
4
,
 
 
 
 
p
u
b
 
b
u
i
l
d
_
t
i
m
e
:
 
f
6
4
,
 
 
 
 
/
/
/
 
`
U
I
N
a
m
e
=
`
 
—
 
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
 
s
t
r
i
n
g
-
t
a
b
l
e
 
k
e
y
 
(
e
.
g
.
 
`
N
a
m
e
:
A
m
e
r
i
c
a
n
s
`
)
.
 
 
 
 
/
/
/
 
g
a
m
e
m
d
 
f
i
l
l
s
 
a
 
h
o
u
s
e
'
s
 
s
t
o
r
e
d
 
d
i
s
p
l
a
y
 
n
a
m
e
 
f
r
o
m
 
t
h
i
s
 
k
e
y
'
s
 
l
o
c
a
l
i
z
e
d
 
t
e
x
t
,
 
 
 
 
/
/
/
 
w
h
i
c
h
 
i
s
 
w
h
a
t
 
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
 
s
c
r
e
e
n
 
s
h
o
w
s
 
i
n
 
t
h
e
 
P
l
a
y
e
r
 
c
o
l
u
m
n
.
 
 
 
 
p
u
b
 
u
i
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
 
 
 
 
/
/
/
 
`
N
a
m
e
=
`
 
—
 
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
 
p
l
a
i
n
 
E
n
g
l
i
s
h
 
n
a
m
e
,
 
t
h
e
 
f
a
l
l
b
a
c
k
 
w
h
e
n
 
`
U
I
N
a
m
e
=
`
 
 
 
 
/
/
/
 
i
s
 
a
b
s
e
n
t
 
o
r
 
i
t
s
 
k
e
y
 
d
o
e
s
 
n
o
t
 
r
e
s
o
l
v
e
.
 
 
 
 
p
u
b
 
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
 
 
 
 
/
/
/
 
A
r
e
s
 
c
o
u
n
t
r
y
 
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
t
a
t
e
 
(
f
l
a
g
/
s
t
a
t
u
s
/
t
a
u
n
t
/
o
r
d
e
r
/
w
e
i
g
h
t
s
 
a
n
d
 
 
 
 
/
/
/
 
o
b
s
e
r
v
e
r
 
a
r
t
)
.
 
G
U
I
/
p
r
o
c
e
s
s
 
s
t
a
t
e
,
 
n
o
t
 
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
 
h
a
s
h
 
i
n
p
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
a
r
e
s
_
c
o
u
n
t
r
y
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
:
:
A
r
e
s
C
o
u
n
t
r
y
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
,
 
 
 
 
/
/
/
 
A
r
e
s
 
c
o
u
n
t
r
y
 
`
P
a
r
a
D
r
o
p
.
*
`
 
/
 
`
P
a
r
a
c
h
u
t
e
.
A
n
i
m
=
`
 
o
v
e
r
r
i
d
e
s
.
 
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
 
 
 
 
/
/
/
 
s
t
a
t
e
:
 
w
h
i
c
h
 
u
n
i
t
s
 
a
 
p
a
r
a
d
r
o
p
 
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
 
s
e
n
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
 
p
a
r
a
d
r
o
p
:
 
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
a
r
e
s
_
c
o
u
n
t
r
y
_
p
a
r
a
d
r
o
p
:
:
A
r
e
s
C
o
u
n
t
r
y
P
a
r
a
d
r
o
p
,
 
 
 
 
/
/
/
 
A
r
e
s
 
c
o
u
n
t
r
y
 
`
A
I
.
P
o
w
e
r
P
l
a
n
t
s
=
`
 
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
.
 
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
 
s
t
a
t
e
:
 
w
h
i
c
h
 
 
 
 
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
 
t
h
e
 
A
I
 
s
p
l
i
c
e
s
 
w
h
e
n
 
i
t
s
 
b
a
s
e
 
r
u
n
s
 
s
h
o
r
t
 
o
f
 
p
o
w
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
 
p
o
w
e
r
_
p
l
a
n
t
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
}
/
/
/
 
T
h
e
 
H
o
u
s
e
 
f
a
c
t
o
r
s
 
[
`
R
u
l
e
S
e
t
:
:
c
o
s
t
_
o
f
`
]
 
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
 
i
n
,
 
e
a
c
h
 
i
n
d
e
x
e
d
 
b
y
/
/
/
 
[
`
O
b
j
e
c
t
T
y
p
e
:
:
f
a
c
t
o
r
_
s
l
o
t
`
]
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
 
`
C
o
s
t
*
M
u
l
t
=
`
 
a
n
d
 
t
h
e
/
/
/
 
H
o
u
s
e
'
s
 
F
a
c
t
o
r
y
P
l
a
n
t
 
p
r
o
d
u
c
t
 
(
H
o
u
s
e
 
`
+
0
x
5
3
9
0
.
.
+
0
x
5
3
A
0
`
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
 
H
o
u
s
e
C
o
s
t
F
a
c
t
o
r
s
 
{
 
 
 
 
p
u
b
 
c
o
u
n
t
r
y
:
 
[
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
;
 
5
]
,
 
 
 
 
p
u
b
 
f
a
c
t
o
r
y
_
p
l
a
n
t
:
 
[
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
;
 
5
]
,
}
i
m
p
l
 
H
o
u
s
e
C
o
s
t
F
a
c
t
o
r
s
 
{
 
 
 
 
/
/
/
 
`
T
e
c
h
n
o
T
y
p
e
C
l
a
s
s
:
:
C
o
s
t
_
O
f
 
@
 
0
x
0
0
7
1
1
F
0
0
`
 
p
a
s
t
 
i
t
s
 
n
u
l
l
-
H
o
u
s
e
 
a
r
m
:
 
 
 
 
/
/
/
 
`
f
t
o
l
(
c
o
s
t
 
*
 
p
l
a
n
t
 
*
 
c
o
u
n
t
r
y
)
`
 
f
o
r
 
f
a
c
t
o
r
 
`
s
l
o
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
7
1
1
F
3
5
.
.
0
x
0
0
7
1
1
F
4
1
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
 
a
d
j
u
s
t
(
&
s
e
l
f
,
 
c
o
s
t
:
 
i
3
2
,
 
s
l
o
t
:
 
u
s
i
z
e
)
 
-
>
 
i
3
2
 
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
M
a
s
k
e
d
X
8
7
C
h
o
p
5
3
 
a
s
 
X
8
7
;
 
 
 
 
 
 
 
 
X
8
7
:
:
f
t
o
l
_
i
3
2
_
l
o
w
_
m
a
s
k
e
d
(
X
8
7
:
:
m
u
l
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
:
:
m
u
l
(
X
8
7
:
:
l
o
a
d
_
i
3
2
(
c
o
s
t
)
,
 
X
8
7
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
s
e
l
f
.
f
a
c
t
o
r
y
_
p
l
a
n
t
[
s
l
o
t
]
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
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
r
y
[
s
l
o
t
]
)
,
 
 
 
 
 
 
 
 
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
r
e
s
 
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
_
G
e
t
C
o
s
t
M
u
l
t
`
 
(
`
1
0
0
4
1
7
8
0
`
,
 
h
o
o
k
 
`
0
x
0
0
5
0
B
E
B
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
i
n
g
 
a
t
 
i
t
s
 
`
r
e
t
 
4
`
 
`
0
x
0
0
5
0
B
F
1
E
`
)
,
 
t
h
e
 
F
a
c
t
o
r
y
P
l
a
n
t
 
f
a
c
t
o
r
 
e
v
e
r
y
 
 
 
 
/
/
/
 
c
a
l
l
e
r
 
s
t
o
r
e
s
 
a
s
 
a
 
f
l
o
a
t
:
 
`
1
 
-
 
(
1
 
-
 
p
r
o
d
u
c
t
)
 
*
 
F
a
c
t
o
r
y
P
l
a
n
t
.
M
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
,
 
 
 
 
/
/
/
 
s
p
i
l
l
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
6
4
 
(
`
1
0
0
4
1
8
3
3
`
)
.
 
A
 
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
 
1
.
0
 
r
e
t
u
r
n
s
 
t
h
e
 
 
 
 
/
/
/
 
s
t
o
c
k
 
p
r
o
d
u
c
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
 
a
r
e
s
_
f
a
c
t
o
r
y
_
p
l
a
n
t
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
s
l
o
t
:
 
u
s
i
z
e
,
 
 
 
 
 
 
 
 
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
 
 
 
 
)
 
-
>
 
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
M
a
s
k
e
d
X
8
7
C
h
o
p
5
3
 
a
s
 
X
8
7
,
 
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
}
;
 
 
 
 
 
 
 
 
l
e
t
 
o
n
e
 
=
 
X
8
7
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
O
N
E
)
;
 
 
 
 
 
 
 
 
l
e
t
 
d
i
s
c
o
u
n
t
 
=
 
X
8
7
:
:
s
u
b
(
o
n
e
,
 
X
8
7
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
s
e
l
f
.
f
a
c
t
o
r
y
_
p
l
a
n
t
[
s
l
o
t
]
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
a
c
t
o
r
 
=
 
X
8
7
:
:
s
t
o
r
e
_
f
6
4
_
m
a
s
k
e
d
_
c
h
o
p
(
X
8
7
:
:
s
u
b
(
 
 
 
 
 
 
 
 
 
 
 
 
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
:
:
m
u
l
(
d
i
s
c
o
u
n
t
,
 
X
8
7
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
)
)
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
X
8
7
:
:
s
t
o
r
e
_
f
3
2
_
m
a
s
k
e
d
_
c
h
o
p
(
X
8
7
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
f
a
c
t
o
r
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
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
j
u
s
t
`
]
 
t
h
r
o
u
g
h
 
[
`
S
e
l
f
:
:
a
r
e
s
_
f
a
c
t
o
r
y
_
p
l
a
n
t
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
 
a
r
e
s
_
a
d
j
u
s
t
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
c
o
s
t
:
 
i
3
2
,
 
 
 
 
 
 
 
 
s
l
o
t
:
 
u
s
i
z
e
,
 
 
 
 
 
 
 
 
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
 
 
 
 
)
 
-
>
 
i
3
2
 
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
M
a
s
k
e
d
X
8
7
C
h
o
p
5
3
 
a
s
 
X
8
7
;
 
 
 
 
 
 
 
 
X
8
7
:
:
f
t
o
l
_
i
3
2
_
l
o
w
_
m
a
s
k
e
d
(
X
8
7
:
:
m
u
l
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
:
:
m
u
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
:
:
l
o
a
d
_
i
3
2
(
c
o
s
t
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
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
s
e
l
f
.
a
r
e
s
_
f
a
c
t
o
r
y
_
p
l
a
n
t
(
s
l
o
t
,
 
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
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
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
r
y
[
s
l
o
t
]
)
,
 
 
 
 
 
 
 
 
)
)
 
 
 
 
}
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
 
C
o
u
n
t
r
y
R
u
l
e
s
 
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
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
n
a
t
i
v
e
 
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
 
d
e
f
a
u
l
t
s
 
a
r
e
 
n
e
u
t
r
a
l
1
.
0
,
 
n
e
v
e
r
 
d
e
r
i
v
e
d
 
z
e
r
o
s
.
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
e
t
e
r
a
n
_
t
y
p
e
s
:
 
C
o
u
n
t
r
y
V
e
t
e
r
a
n
c
y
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
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
e
n
t
_
c
o
u
n
t
r
y
:
 
S
t
r
i
n
g
:
:
n
e
w
(
)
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
:
 
f
a
l
s
e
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
_
p
a
s
s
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
 
 
 
 
 
 
 
 
 
 
 
 
w
a
l
l
_
o
w
n
e
r
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
a
t
t
a
c
h
_
t
y
p
e
s
:
 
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
d
u
r
a
t
i
o
n
_
o
v
e
r
r
i
d
e
s
:
 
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
d
e
l
a
y
s
:
 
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
i
n
i
t
i
a
l
_
d
e
l
a
y
s
:
 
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
r
e
c
r
e
a
t
i
o
n
_
d
e
l
a
y
s
:
 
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
a
t
t
a
c
h
_
o
n
_
o
w
n
e
r
_
c
h
a
n
g
e
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
c
o
m
e
_
m
u
l
t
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
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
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
_
m
u
l
t
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
r
_
u
n
i
t
s
_
m
u
l
t
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
r
_
a
i
r
c
r
a
f
t
_
m
u
l
t
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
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
s
_
m
u
l
t
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
r
_
d
e
f
e
n
s
e
s
_
m
u
l
t
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
_
m
u
l
t
s
:
 
[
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
;
 
5
]
,
 
 
 
 
 
 
 
 
 
 
 
 
s
p
e
e
d
_
m
u
l
t
s
:
 
[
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
;
 
3
]
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
t
i
m
e
_
m
u
l
t
s
:
 
[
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
;
 
5
]
,
 
 
 
 
 
 
 
 
 
 
 
 
r
o
f
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
f
i
r
e
p
o
w
e
r
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
s
p
e
e
d
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
r
_
s
p
e
e
d
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
r
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
t
i
m
e
:
 
1
.
0
,
 
 
 
 
 
 
 
 
 
 
 
 
u
i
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
a
r
e
s
_
c
o
u
n
t
r
y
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
:
:
A
r
e
s
C
o
u
n
t
r
y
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
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
a
d
r
o
p
:
 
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
a
r
e
s
_
c
o
u
n
t
r
y
_
p
a
r
a
d
r
o
p
:
:
A
r
e
s
C
o
u
n
t
r
y
P
a
r
a
d
r
o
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
,
 
 
 
 
 
 
 
 
 
 
 
 
p
o
w
e
r
_
p
l
a
n
t
s
:
 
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
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
i
m
p
l
 
C
o
u
n
t
r
y
R
u
l
e
s
 
{
 
 
 
 
f
n
 
f
r
o
m
_
i
n
i
_
s
e
c
t
i
o
n
(
s
e
c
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
S
e
c
t
i
o
n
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
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
F
i
l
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
 
t
y
p
e
d
 
P
r
o
c
e
s
s
 
r
e
c
e
i
p
t
;
 
n
e
i
t
h
e
r
 
v
e
t
e
r
a
n
 
l
i
s
t
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
n
o
r
 
e
a
r
l
i
e
r
 
C
o
l
o
r
 
s
t
r
i
n
g
s
 
a
r
e
 
r
e
-
r
e
s
o
l
v
e
d
 
a
g
a
i
n
s
t
 
f
i
n
a
l
 
c
a
t
a
l
o
g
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
t
y
p
e
s
:
 
C
o
u
n
t
r
y
V
e
t
e
r
a
n
c
y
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
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
e
n
t
_
c
o
u
n
t
r
y
:
 
S
t
r
i
n
g
:
:
n
e
w
(
)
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
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
b
o
o
l
(
"
M
u
l
t
i
p
l
a
y
"
,
 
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
)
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
_
p
a
s
s
i
v
e
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
b
o
o
l
(
"
M
u
l
t
i
p
l
a
y
P
a
s
s
i
v
e
"
,
 
f
a
l
s
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
w
a
l
l
_
o
w
n
e
r
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
b
o
o
l
(
"
W
a
l
l
O
w
n
e
r
"
,
 
t
r
u
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
a
t
t
a
c
h
_
t
y
p
e
s
:
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
l
i
s
t
(
"
A
t
t
a
c
h
E
f
f
e
c
t
.
A
t
t
a
c
h
T
y
p
e
s
"
,
 
0
x
8
0
0
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
t
o
k
e
n
s
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
o
k
e
n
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
t
o
k
e
n
|
 
t
o
k
e
n
.
t
r
i
m
(
)
.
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
d
u
r
a
t
i
o
n
_
o
v
e
r
r
i
d
e
s
:
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
i
n
t
_
l
i
s
t
(
"
A
t
t
a
c
h
E
f
f
e
c
t
.
D
u
r
a
t
i
o
n
O
v
e
r
r
i
d
e
s
"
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
d
e
l
a
y
s
:
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
i
n
t
_
l
i
s
t
(
"
A
t
t
a
c
h
E
f
f
e
c
t
.
D
e
l
a
y
s
"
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
i
n
i
t
i
a
l
_
d
e
l
a
y
s
:
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
i
n
t
_
l
i
s
t
(
"
A
t
t
a
c
h
E
f
f
e
c
t
.
I
n
i
t
i
a
l
D
e
l
a
y
s
"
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
r
e
c
r
e
a
t
i
o
n
_
d
e
l
a
y
s
:
 
s
e
c
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
a
d
_
i
n
t
_
l
i
s
t
(
"
A
t
t
a
c
h
E
f
f
e
c
t
.
R
e
c
r
e
a
t
i
o
n
D
e
l
a
y
s
"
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
 
 
 
 
 
 
 
 
 
 
 
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
a
t
t
a
c
h
_
o
n
_
o
w
n
e
r
_
c
h
a
n
g
e
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
p
h
o
b
o
s
_
n
u
l
l
a
b
l
e
_
b
o
o
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
A
t
t
a
c
h
E
f
f
e
c
t
.
A
t
t
a
c
h
O
n
O
w
n
e
r
C
h
a
n
g
e
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
.
a
t
t
a
c
h
_
e
f
f
e
c
t
_
a
t
t
a
c
h
_
o
n
_
o
w
n
e
r
_
c
h
a
n
g
e
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
I
n
c
o
m
e
M
u
l
t
 
i
s
 
a
 
r
a
w
 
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
N
O
T
 
a
 
p
e
r
c
e
n
t
)
.
 
R
o
u
n
d
 
i
n
 
f
6
4
 
t
o
 
a
v
o
i
d
 
f
3
2
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
r
i
f
t
;
 
a
b
s
e
n
t
 
-
>
 
t
h
e
 
n
e
u
t
r
a
l
 
1
.
0
 
(
s
t
o
c
k
)
.
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
H
o
u
s
e
T
y
p
e
C
l
a
s
s
:
:
R
e
a
d
I
N
I
 
s
t
o
r
e
s
 
t
h
e
s
e
 
a
s
 
f
l
o
a
t
s
 
(
`
F
S
T
P
 
d
w
o
r
d
`
 
a
t
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
0
x
0
0
5
1
1
A
D
D
.
.
0
x
0
0
5
1
1
B
5
9
 
a
n
d
 
0
x
0
0
5
1
1
D
0
B
)
.
 
 
 
 
 
 
 
 
 
 
 
 
i
n
c
o
m
e
_
m
u
l
t
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
_
t
o
_
f
l
o
a
t
(
"
I
n
c
o
m
e
M
u
l
t
"
,
 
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
r
m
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
_
m
u
l
t
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
f
l
o
a
t
(
"
A
r
m
o
r
I
n
f
a
n
t
r
y
M
u
l
t
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
r
_
u
n
i
t
s
_
m
u
l
t
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
f
l
o
a
t
(
"
A
r
m
o
r
U
n
i
t
s
M
u
l
t
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
r
_
a
i
r
c
r
a
f
t
_
m
u
l
t
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
f
l
o
a
t
(
"
A
r
m
o
r
A
i
r
c
r
a
f
t
M
u
l
t
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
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
s
_
m
u
l
t
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
f
l
o
a
t
(
"
A
r
m
o
r
B
u
i
l
d
i
n
g
s
M
u
l
t
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
r
_
d
e
f
e
n
s
e
s
_
m
u
l
t
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
f
l
o
a
t
(
"
A
r
m
o
r
D
e
f
e
n
s
e
s
M
u
l
t
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
_
m
u
l
t
s
:
 
[
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
C
o
s
t
I
n
f
a
n
t
r
y
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
C
o
s
t
U
n
i
t
s
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
C
o
s
t
A
i
r
c
r
a
f
t
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
C
o
s
t
B
u
i
l
d
i
n
g
s
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
C
o
s
t
D
e
f
e
n
s
e
s
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
]
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
k
e
y
|
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
_
t
o
_
f
l
o
a
t
(
k
e
y
,
 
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
)
,
 
 
 
 
 
 
 
 
 
 
 
 
s
p
e
e
d
_
m
u
l
t
s
:
 
[
"
S
p
e
e
d
I
n
f
a
n
t
r
y
M
u
l
t
"
,
 
"
S
p
e
e
d
U
n
i
t
s
M
u
l
t
"
,
 
"
S
p
e
e
d
A
i
r
c
r
a
f
t
M
u
l
t
"
]
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
k
e
y
|
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
_
t
o
_
f
l
o
a
t
(
k
e
y
,
 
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
)
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
t
i
m
e
_
m
u
l
t
s
:
 
[
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
B
u
i
l
d
T
i
m
e
I
n
f
a
n
t
r
y
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
B
u
i
l
d
T
i
m
e
U
n
i
t
s
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
B
u
i
l
d
T
i
m
e
A
i
r
c
r
a
f
t
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
B
u
i
l
d
T
i
m
e
B
u
i
l
d
i
n
g
s
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
B
u
i
l
d
T
i
m
e
D
e
f
e
n
s
e
s
M
u
l
t
"
,
 
 
 
 
 
 
 
 
 
 
 
 
]
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
k
e
y
|
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
_
t
o
_
f
l
o
a
t
(
k
e
y
,
 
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
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
i
r
e
p
o
w
e
r
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
(
"
F
i
r
e
p
o
w
e
r
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
s
p
e
e
d
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
(
"
G
r
o
u
n
d
s
p
e
e
d
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
r
_
s
p
e
e
d
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
(
"
A
i
r
s
p
e
e
d
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
r
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
(
"
A
r
m
o
r
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
r
o
f
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
(
"
R
O
F
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
(
"
C
o
s
t
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
t
i
m
e
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
(
"
B
u
i
l
d
T
i
m
e
"
,
 
1
.
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
b
s
t
r
a
c
t
T
y
p
e
C
l
a
s
s
:
:
R
e
a
d
I
N
I
:
 
`
N
a
m
e
`
 
i
n
t
o
 
0
x
3
1
 
b
y
t
e
s
 
(
0
x
0
0
4
1
0
A
A
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
`
U
I
N
a
m
e
`
 
i
n
t
o
 
0
x
2
0
 
(
0
x
0
0
4
1
0
A
F
B
)
.
 
 
 
 
 
 
 
 
 
 
 
 
u
i
_
n
a
m
e
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
n
a
m
e
(
"
U
I
N
a
m
e
"
,
 
0
x
2
0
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
,
 
 
 
 
 
 
 
 
 
 
 
 
n
a
m
e
:
 
s
e
c
t
i
o
n
.
r
e
a
d
_
n
a
m
e
(
"
N
a
m
e
"
,
 
0
x
3
1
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
:
 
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
a
r
e
s
_
c
o
u
n
t
r
y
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
:
:
A
r
e
s
C
o
u
n
t
r
y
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
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
a
d
r
o
p
:
 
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
a
r
e
s
_
c
o
u
n
t
r
y
_
p
a
r
a
d
r
o
p
:
:
A
r
e
s
C
o
u
n
t
r
y
P
a
r
a
d
r
o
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
,
 
 
 
 
 
 
 
 
 
 
 
 
p
o
w
e
r
_
p
l
a
n
t
s
:
 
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
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
S
t
a
b
l
e
 
s
o
u
r
c
e
-
o
r
d
e
r
 
i
d
e
n
t
i
t
y
 
i
n
 
t
h
e
 
`
[
C
o
u
n
t
r
i
e
s
]
`
 
r
e
g
i
s
t
r
y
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
 
H
a
s
h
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
 
s
t
r
u
c
t
 
C
o
u
n
t
r
y
I
d
x
(
p
u
b
 
u
1
6
)
;
/
/
/
 
W
h
i
c
h
 
o
f
 
t
h
e
 
f
o
u
r
 
`
[
S
i
d
e
]
`
 
s
c
o
r
e
 
t
h
e
m
e
s
 
a
 
s
c
o
r
e
 
d
i
a
l
o
g
 
a
s
k
s
 
f
o
r
.
 
T
h
e
 
t
w
o
/
/
/
 
s
i
t
e
s
 
c
h
o
o
s
e
 
o
n
 
d
a
t
a
 
g
a
m
e
m
d
 
a
l
r
e
a
d
y
 
h
o
l
d
s
:
 
t
h
e
 
c
a
m
p
a
i
g
n
 
d
i
a
l
o
g
 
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
/
/
/
 
e
l
a
p
s
e
d
 
a
n
d
 
p
a
r
 
t
i
m
e
s
 
a
t
 
`
0
x
6
C
9
2
3
1
`
 
(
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
H
a
n
d
l
e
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
A
`
/
/
/
 
`
0
x
1
0
0
2
F
9
2
0
`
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
 
`
0
x
6
C
9
2
2
C
`
,
 
`
+
0
x
1
7
8
`
 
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
 
a
t
 
o
r
 
u
n
d
e
r
/
/
/
 
p
a
r
,
 
e
l
s
e
 
`
+
0
x
1
9
8
`
)
,
 
a
n
d
 
t
h
e
 
s
k
i
r
m
i
s
h
 
d
i
a
l
o
g
 
r
e
a
d
s
 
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
+
0
x
1
F
5
`
 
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
 
(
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
/
/
/
 
`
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
`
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
 
`
0
x
5
C
9
B
7
5
`
,
 
`
+
0
x
1
B
8
`
 
w
h
e
n
 
n
o
t
 
d
e
f
e
a
t
e
d
,
 
e
l
s
e
/
/
/
 
`
+
0
x
1
D
8
`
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
c
o
r
e
T
h
e
m
e
 
{
 
 
 
 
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
 
b
o
o
l
 
}
,
 
 
 
 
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
:
 
b
o
o
l
 
}
,
}
/
/
/
 
T
h
e
 
i
n
s
i
g
n
i
a
 
g
a
m
e
m
d
'
s
 
s
t
o
c
k
 
s
e
l
e
c
t
i
o
n
 
c
h
a
i
n
 
h
a
s
 
n
o
 
e
n
t
r
y
 
f
o
r
:
 
b
o
t
h
/
/
/
 
`
H
o
u
s
e
T
y
p
e
E
x
t
:
:
I
n
i
t
i
a
l
i
z
e
`
'
s
 
u
n
k
n
o
w
n
-
c
o
u
n
t
r
y
 
b
r
a
n
c
h
 
(
`
0
x
1
0
0
1
C
4
1
3
`
)
 
a
n
d
/
/
/
 
`
G
a
m
e
_
G
e
t
F
l
a
g
S
u
r
f
a
c
e
`
'
s
 
n
u
l
l
-
s
u
r
f
a
c
e
 
b
r
a
n
c
h
 
(
`
0
x
4
E
3
5
6
7
`
)
 
a
n
s
w
e
r
 
w
i
t
h
 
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
 
c
o
n
s
t
 
S
T
O
C
K
_
U
N
K
N
O
W
N
_
I
N
S
I
G
N
I
A
:
 
&
s
t
r
 
=
 
"
r
a
n
i
.
p
c
x
"
;
/
/
/
 
T
h
e
 
`
[
S
i
d
e
]
`
 
s
c
o
r
e
-
s
c
r
e
e
n
 
f
i
l
e
 
n
a
m
e
s
 
o
n
e
 
m
a
t
c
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
/
/
/
 
`
G
a
m
e
_
L
o
a
d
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
A
s
s
e
t
s
`
 
(
`
0
x
1
0
0
2
F
3
A
0
`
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
 
`
0
x
7
2
D
3
0
0
`
)
,
/
/
/
 
`
G
a
m
e
_
L
o
a
d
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
A
s
s
e
t
s
`
 
(
`
0
x
1
0
0
2
F
4
3
0
`
,
 
`
0
x
7
2
D
7
3
0
`
)
 
a
n
d
/
/
/
 
`
G
a
m
e
_
G
e
t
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
S
c
r
e
e
n
B
a
r
`
 
(
`
0
x
1
0
0
2
F
3
0
0
`
,
 
`
0
x
5
C
A
1
1
0
`
)
.
 
E
a
c
h
 
n
a
m
e
 
i
s
/
/
/
 
s
u
b
s
t
i
t
u
t
e
d
 
o
n
 
i
t
s
 
o
w
n
;
 
`
N
o
n
e
`
 
k
e
e
p
s
 
t
h
a
t
 
n
a
m
e
'
s
 
f
i
x
e
d
 
s
t
o
c
k
 
t
a
b
l
e
 
e
n
t
r
y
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
i
d
e
S
c
o
r
e
A
r
t
<
'
a
>
 
{
 
 
 
 
p
u
b
 
c
a
m
p
a
i
g
n
_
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
 
s
t
r
>
,
 
 
 
 
p
u
b
 
c
a
m
p
a
i
g
n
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
 
s
t
r
>
,
 
 
 
 
p
u
b
 
c
a
m
p
a
i
g
n
_
a
n
i
m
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
&
'
a
 
s
t
r
>
,
 
 
 
 
p
u
b
 
c
a
m
p
a
i
g
n
_
p
a
l
e
t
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
&
'
a
 
s
t
r
>
,
 
 
 
 
p
u
b
 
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
 
s
t
r
>
,
 
 
 
 
/
/
/
 
P
a
t
t
e
r
n
 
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
 
`
~
~
`
 
r
e
c
e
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
-
d
i
g
i
t
 
b
a
n
d
 
n
u
m
b
e
r
 
(
b
a
n
d
 
+
 
1
)
.
 
 
 
 
p
u
b
 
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
b
a
r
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
 
s
t
r
>
,
 
 
 
 
p
u
b
 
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
l
e
t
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
&
'
a
 
s
t
r
>
,
}
/
/
/
 
S
t
a
b
l
e
 
s
o
u
r
c
e
-
o
r
d
e
r
 
i
d
e
n
t
i
t
y
 
i
n
 
t
h
e
 
`
[
S
i
d
e
s
]
`
 
r
e
g
i
s
t
r
y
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
 
H
a
s
h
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
i
d
e
I
d
x
(
p
u
b
 
u
8
)
;
/
/
/
 
V
E
R
A
'
s
 
b
o
u
n
d
 
o
n
 
`
[
A
I
]
 
A
I
B
a
s
e
S
p
a
c
i
n
g
=
`
'
s
 
m
a
g
n
i
t
u
d
e
.
 
T
h
e
 
b
a
s
e
 
r
e
s
e
r
v
a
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
5
5
F
1
0
`
)
,
 
i
t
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
 
r
e
p
a
i
r
 
(
`
0
x
0
0
4
5
6
1
F
0
`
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
 
p
l
u
s
 
f
i
v
e
/
/
/
 
s
p
a
c
i
n
g
s
)
 
a
n
d
 
t
h
e
 
A
I
 
s
i
t
e
 
s
e
a
r
c
h
 
(
`
0
x
0
0
5
0
B
7
6
0
`
)
 
w
a
l
k
 
c
e
l
l
 
r
e
c
t
a
n
g
l
e
s
/
/
/
 
g
r
o
w
n
 
b
y
 
i
t
,
 
s
o
 
a
 
v
a
l
u
e
 
n
e
a
r
 
e
i
t
h
e
r
 
e
n
d
 
o
f
 
`
i
3
2
`
 
w
a
l
k
s
 
a
b
o
u
t
 
2
^
3
1
 
b
y
 
2
^
3
1
/
/
/
 
c
e
l
l
s
 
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
 
t
h
e
 
m
a
t
c
h
;
 
r
e
t
a
i
l
 
s
p
a
c
e
s
 
b
a
s
e
s
 
b
y
 
1
.
p
u
b
 
c
o
n
s
t
 
A
I
_
B
A
S
E
_
S
P
A
C
I
N
G
_
L
I
M
I
T
:
 
i
3
2
 
=
 
1
6
;
/
/
/
 
R
e
g
i
s
t
r
y
 
s
e
c
t
i
o
n
 
n
a
m
e
s
 
i
n
 
r
u
l
e
s
.
i
n
i
 
a
n
d
 
t
h
e
i
r
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
c
a
t
e
g
o
r
y
.
c
o
n
s
t
 
T
Y
P
E
_
R
E
G
I
S
T
R
I
E
S
:
 
&
[
(
&
s
t
r
,
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
)
]
 
=
 
&
[
 
 
 
 
(
"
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
"
,
 
O
b
j
e
c
t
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
I
n
f
a
n
t
r
y
)
,
 
 
 
 
(
"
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
"
,
 
O
b
j
e
c
t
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
V
e
h
i
c
l
e
)
,
 
 
 
 
(
"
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
"
,
 
O
b
j
e
c
t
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
,
 
 
 
 
(
"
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
"
,
 
O
b
j
e
c
t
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
B
u
i
l
d
i
n
g
)
,
]
;
/
/
/
 
A
 
`
[
G
e
n
e
r
a
l
]
`
 
a
n
i
m
a
t
i
o
n
 
r
e
f
e
r
e
n
c
e
 
p
a
r
s
e
d
 
f
r
o
m
 
r
u
l
e
s
.
i
n
i
 
+
 
a
r
t
.
i
n
i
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
 
n
a
m
e
 
c
o
m
e
s
 
f
r
o
m
 
r
u
l
e
s
.
i
n
i
 
`
[
G
e
n
e
r
a
l
]
`
 
(
e
.
g
.
,
 
W
a
r
p
I
n
=
W
A
R
P
I
N
)
.
/
/
/
 
T
h
e
 
r
a
t
e
 
c
o
m
e
s
 
f
r
o
m
 
t
h
e
 
a
n
i
m
'
s
 
o
w
n
 
a
r
t
.
i
n
i
 
s
e
c
t
i
o
n
 
(
e
.
g
.
,
 
`
[
W
A
R
P
I
N
]
`
 
R
a
t
e
=
1
2
0
)
.
/
/
/
/
/
/
 
W
e
s
t
w
o
o
d
 
I
N
I
 
t
r
e
a
t
s
 
`
;
`
 
a
s
 
a
 
c
o
m
m
e
n
t
 
m
a
r
k
e
r
,
 
s
o
 
`
W
a
r
p
O
u
t
=
W
A
R
P
O
U
T
;
W
A
K
E
2
`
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
 
`
W
A
R
P
O
U
T
`
 
—
 
t
h
e
 
`
;
W
A
K
E
2
`
 
p
o
r
t
i
o
n
 
i
s
 
a
 
c
o
m
m
e
n
t
,
 
N
O
T
 
a
 
s
e
c
o
n
d
a
r
y
/
/
/
 
a
n
i
m
.
 
T
h
e
 
r
e
t
a
i
l
 
e
n
g
i
n
e
 
b
e
h
a
v
e
s
 
t
h
e
 
s
a
m
e
 
w
a
y
.
 
A
 
2
0
2
6
-
0
5
-
2
0
 
t
r
a
c
e
 
c
l
a
i
m
e
d
/
/
/
 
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
a
 
"
p
r
i
m
a
r
y
;
s
e
c
o
n
d
a
r
y
"
 
d
e
l
i
m
i
t
e
r
)
 
b
u
t
 
t
h
e
 
c
l
a
i
m
 
w
a
s
 
b
a
s
e
d
 
o
n
 
a
/
/
/
 
d
o
c
 
m
i
s
i
n
t
e
r
p
r
e
t
a
t
i
o
n
;
 
n
o
 
G
h
i
d
r
a
 
e
v
i
d
e
n
c
e
 
s
u
p
p
o
r
t
s
 
a
 
s
e
c
o
n
d
a
r
y
-
a
n
i
m
 
p
a
r
s
e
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
 
A
n
i
m
R
e
f
 
{
 
 
 
 
/
/
/
 
S
H
P
 
a
n
i
m
a
t
i
o
n
 
n
a
m
e
 
(
u
p
p
e
r
c
a
s
e
)
,
 
e
.
g
.
,
 
"
W
A
R
P
I
N
"
.
 
 
 
 
p
u
b
 
n
a
m
e
:
 
S
t
r
i
n
g
,
}
/
/
/
 
`
f
t
o
l
(
m
i
n
u
t
e
s
 
*
 
9
0
0
.
0
)
`
 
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
o
c
e
s
s
'
s
 
5
3
-
b
i
t
 
c
h
o
p
 
c
o
n
t
r
o
l
 
w
o
r
d
:
 
t
h
e
/
/
/
 
f
r
a
m
e
s
 
o
f
 
a
 
r
u
l
e
s
 
v
a
l
u
e
 
a
u
t
h
o
r
e
d
 
i
n
 
m
i
n
u
t
e
s
 
(
t
h
e
 
9
0
0
.
0
 
i
s
 
t
h
e
 
d
o
u
b
l
e
 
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
7
E
2
7
F
8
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
 
n
a
t
i
v
e
_
m
i
n
u
t
e
s
_
t
o
_
f
r
a
m
e
s
(
m
i
n
u
t
e
s
:
 
f
6
4
)
 
-
>
 
i
3
2
 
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
M
a
s
k
e
d
X
8
7
C
h
o
p
5
3
 
a
s
 
X
8
7
,
 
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
}
;
 
 
 
 
X
8
7
:
:
f
t
o
l
_
i
3
2
_
l
o
w
_
m
a
s
k
e
d
(
X
8
7
:
:
m
u
l
(
 
 
 
 
 
 
 
 
X
8
7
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
m
i
n
u
t
e
s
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
,
 
 
 
 
 
 
 
 
X
8
7
:
:
l
o
a
d
_
i
3
2
(
9
0
0
)
,
 
 
 
 
)
)
}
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
 
G
e
n
e
r
a
l
 
s
p
o
t
l
i
g
h
t
 
i
n
p
u
t
s
,
 
R
u
l
e
s
+
7
8
8
.
.
7
A
8
.
 
C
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
6
6
6
0
F
3
.
.
6
6
6
1
3
F
;
/
/
/
 
R
e
a
d
G
e
n
e
r
a
l
6
7
1
7
4
8
.
.
6
7
1
8
1
6
 
u
s
e
s
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
s
,
 
e
x
a
c
t
-
c
a
s
e
 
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
e
r
s
,
/
/
/
 
a
n
d
 
n
o
 
c
l
a
m
p
.
 
D
o
u
b
l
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
 
n
a
t
i
v
e
 
p
a
r
s
e
r
'
s
 
b
i
n
a
r
y
3
2
 
p
r
o
m
o
t
i
o
n
 
b
i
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
,
 
H
a
s
h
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
 
s
t
r
u
c
t
 
S
p
o
t
l
i
g
h
t
R
u
l
e
s
 
{
 
 
 
 
p
u
b
 
m
o
v
e
m
e
n
t
_
r
a
d
i
u
s
:
 
i
3
2
,
 
 
 
 
p
u
b
 
l
o
c
a
t
i
o
n
_
r
a
d
i
u
s
:
 
i
3
2
,
 
 
 
 
p
u
b
 
s
p
e
e
d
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
 
 
 
 
p
u
b
 
a
c
c
e
l
e
r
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
 
 
 
 
p
u
b
 
a
n
g
l
e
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
 
 
 
 
p
u
b
 
r
a
d
i
u
s
:
 
i
3
2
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
 
S
p
o
t
l
i
g
h
t
R
u
l
e
s
 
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
 
a
s
 
D
;
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
o
v
e
m
e
n
t
_
r
a
d
i
u
s
:
 
2
0
0
0
,
 
 
 
 
 
 
 
 
 
 
 
 
l
o
c
a
t
i
o
n
_
r
a
d
i
u
s
:
 
1
0
0
0
,
 
 
 
 
 
 
 
 
 
 
 
 
s
p
e
e
d
:
 
D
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
a
9
9
9
9
9
9
9
9
9
9
9
9
a
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
c
c
e
l
e
r
a
t
i
o
n
:
 
D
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
7
4
7
a
e
1
4
7
a
e
1
4
7
b
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
n
g
l
e
:
 
D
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
4
0
3
4
0
0
0
0
0
0
0
0
0
0
0
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
r
a
d
i
u
s
:
 
1
7
5
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
i
m
p
l
 
S
p
o
t
l
i
g
h
t
R
u
l
e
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
 
r
e
a
d
_
p
a
s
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
 
s
e
c
t
i
o
n
:
 
&
I
n
i
S
e
c
t
i
o
n
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
m
o
v
e
m
e
n
t
_
r
a
d
i
u
s
 
=
 
s
e
c
t
i
o
n
.
r
e
a
d
_
i
n
t
(
"
S
p
o
t
l
i
g
h
t
M
o
v
e
m
e
n
t
R
a
d
i
u
s
"
,
 
s
e
l
f
.
m
o
v
e
m
e
n
t
_
r
a
d
i
u
s
)
;
 
 
 
 
 
 
 
 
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
_
r
a
d
i
u
s
 
=
 
s
e
c
t
i
o
n
.
r
e
a
d
_
i
n
t
(
"
S
p
o
t
l
i
g
h
t
L
o
c
a
t
i
o
n
R
a
d
i
u
s
"
,
 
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
_
r
a
d
i
u
s
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
s
p
e
e
d
 
=
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
_
b
i
t
s
(
"
S
p
o
t
l
i
g
h
t
S
p
e
e
d
"
,
 
s
e
l
f
.
s
p
e
e
d
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
a
c
c
e
l
e
r
a
t
i
o
n
 
=
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
_
b
i
t
s
(
"
S
p
o
t
l
i
g
h
t
A
c
c
e
l
e
r
a
t
i
o
n
"
,
 
s
e
l
f
.
a
c
c
e
l
e
r
a
t
i
o
n
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
a
n
g
l
e
 
=
 
s
e
c
t
i
o
n
.
r
e
a
d
_
d
o
u
b
l
e
_
b
i
t
s
(
"
S
p
o
t
l
i
g
h
t
A
n
g
l
e
"
,
 
s
e
l
f
.
a
n
g
l
e
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
a
d
i
u
s
 
=
 
s
e
c
t
i
o
n
.
r
e
a
d
_
i
n
t
(
"
S
p
o
t
l
i
g
h
t
R
a
d
i
u
s
"
,
 
s
e
l
f
.
r
a
d
i
u
s
)
;
 
 
 
 
}
}
/
/
/
 
`
[
G
e
n
e
r
a
l
]
 
A
I
I
o
n
C
a
n
n
o
n
*
V
a
l
u
e
=
`
:
 
`
R
u
l
e
s
C
l
a
s
s
:
:
R
e
a
d
G
e
n
e
r
a
l
`
 
r
e
a
d
s
 
e
a
c
h
/
/
/
 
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
 
I
n
t
V
e
c
t
o
r
 
r
e
a
d
e
r
 
`
0
x
0
0
4
7
5
D
7
0
`
 
w
i
t
h
 
t
h
e
 
f
i
e
l
d
 
a
s
 
i
t
s
 
d
e
f
a
u
l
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
6
7
0
8
0
1
.
.
0
x
0
0
6
7
0
A
E
6
`
,
 
l
i
s
t
s
 
a
t
 
`
R
u
l
e
s
+
0
x
1
1
9
4
`
 
s
t
e
p
 
`
0
x
1
C
`
,
 
i
n
 
f
i
e
l
d
/
/
/
 
o
r
d
e
r
)
;
 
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
 
e
m
p
t
y
.
 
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
/
/
/
 
A
I
_
F
i
n
d
B
e
s
t
R
a
l
l
y
T
a
r
g
e
t
 
@
 
0
x
0
0
5
0
C
B
F
0
`
 
v
a
l
u
e
s
 
a
n
 
e
n
e
m
y
 
o
b
j
e
c
t
 
b
y
 
i
t
s
 
k
i
n
d
'
s
/
/
/
 
l
i
s
t
,
 
i
n
d
e
x
e
d
 
b
y
 
t
h
e
 
f
i
r
i
n
g
 
h
o
u
s
e
'
s
 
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
`
s
i
m
:
:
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
:
:
a
i
_
f
i
r
e
`
)
.
/
/
/
 
R
e
t
a
i
l
 
c
o
m
m
e
n
t
s
 
o
u
t
 
t
h
e
 
P
l
u
g
,
 
H
e
l
i
p
a
d
 
a
n
d
 
T
e
m
p
l
e
 
k
e
y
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
 
A
i
I
o
n
C
a
n
n
o
n
V
a
l
u
e
s
 
{
 
 
 
 
p
u
b
 
c
o
n
_
y
a
r
d
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
w
a
r
_
f
a
c
t
o
r
y
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
p
o
w
e
r
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
t
e
c
h
_
c
e
n
t
e
r
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
e
n
g
i
n
e
e
r
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
t
h
i
e
f
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
h
a
r
v
e
s
t
e
r
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
m
c
v
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
a
p
c
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
b
a
s
e
_
d
e
f
e
n
s
e
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
p
l
u
g
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
h
e
l
i
p
a
d
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
t
e
m
p
l
e
:
 
V
e
c
<
i
3
2
>
,
}
i
m
p
l
 
A
i
I
o
n
C
a
n
n
o
n
V
a
l
u
e
s
 
{
 
 
 
 
f
n
 
r
e
a
d
(
g
e
n
e
r
a
l
:
 
&
I
n
i
S
e
c
t
i
o
n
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
 
l
i
s
t
 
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
 
g
e
n
e
r
a
l
.
r
e
a
d
_
i
n
t
_
l
i
s
t
(
k
e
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
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
o
n
_
y
a
r
d
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
C
o
n
Y
a
r
d
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
_
f
a
c
t
o
r
y
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
W
a
r
F
a
c
t
o
r
y
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
p
o
w
e
r
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
P
o
w
e
r
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
c
h
_
c
e
n
t
e
r
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
T
e
c
h
C
e
n
t
e
r
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
e
n
g
i
n
e
e
r
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
E
n
g
i
n
e
e
r
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
h
i
e
f
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
T
h
i
e
f
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
r
v
e
s
t
e
r
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
H
a
r
v
e
s
t
e
r
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
m
c
v
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
M
C
V
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
a
p
c
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
A
P
C
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
b
a
s
e
_
d
e
f
e
n
s
e
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
B
a
s
e
D
e
f
e
n
s
e
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
p
l
u
g
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
P
l
u
g
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
l
i
p
a
d
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
H
e
l
i
p
a
d
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
m
p
l
e
:
 
l
i
s
t
(
"
A
I
I
o
n
C
a
n
n
o
n
T
e
m
p
l
e
V
a
l
u
e
"
)
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
I
m
m
u
t
a
b
l
e
 
H
o
u
s
e
T
y
p
e
 
s
c
a
l
a
r
 
i
n
p
u
t
s
 
t
o
 
S
e
t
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
4
F
6
E
C
0
.
 
T
h
i
s
 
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
/
 
k
e
e
p
s
 
n
a
m
e
 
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
 
w
i
t
h
 
R
u
l
e
S
e
t
;
 
i
t
 
i
s
 
n
o
t
 
a
n
o
t
h
e
r
 
m
u
t
a
b
l
e
 
c
o
u
n
t
r
y
 
t
a
b
l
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
 
C
o
u
n
t
r
y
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
B
i
a
s
e
s
 
{
 
 
 
 
p
u
b
 
f
i
r
e
p
o
w
e
r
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
s
p
e
e
d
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
 
 
 
 
p
u
b
 
a
i
r
_
s
p
e
e
d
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
 
 
 
 
p
u
b
 
a
r
m
o
r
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
 
 
 
 
p
u
b
 
r
o
f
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
 
 
 
 
p
u
b
 
c
o
s
t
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
 
 
 
 
p
u
b
 
b
u
i
l
d
_
t
i
m
e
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
 
C
o
u
n
t
r
y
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
B
i
a
s
e
s
 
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
 
 
 
 
 
 
 
 
 
 
 
 
f
i
r
e
p
o
w
e
r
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
O
N
E
,
 
 
 
 
 
 
 
 
 
 
 
 
g
r
o
u
n
d
_
s
p
e
e
d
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
O
N
E
,
 
 
 
 
 
 
 
 
 
 
 
 
a
i
r
_
s
p
e
e
d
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
O
N
E
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
m
o
r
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
O
N
E
,
 
 
 
 
 
 
 
 
 
 
 
 
r
o
f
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
O
N
E
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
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
O
N
E
,
 
 
 
 
 
 
 
 
 
 
 
 
b
u
i
l
d
_
t
i
m
e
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
O
N
E
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
f
n
 
n
e
x
t
_
r
u
l
e
_
s
e
t
_
s
e
r
i
a
l
(
)
 
-
>
 
u
6
4
 
{
 
 
 
 
s
t
a
t
i
c
 
S
E
R
I
A
L
S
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
 
 
 
 
S
E
R
I
A
L
S
.
f
e
t
c
h
_
a
d
d
(
1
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
 
+
 
1
}
/
/
/
 
O
(
1
)
 
i
n
d
e
x
 
i
n
t
o
 
`
R
u
l
e
S
e
t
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
i
s
t
`
.
 
R
e
s
o
l
v
e
d
 
o
n
c
e
 
f
r
o
m
 
a
 
n
a
m
e
 
(
o
r
 
f
r
o
m
 
a
n
/
/
/
 
i
n
t
e
r
n
e
d
 
i
d
 
v
i
a
 
t
h
e
 
s
i
m
 
`
T
y
p
e
H
a
n
d
l
e
T
a
b
l
e
`
)
,
 
t
h
e
n
 
d
e
r
e
f
e
r
e
n
c
e
d
 
d
i
r
e
c
t
l
y
 
—
/
/
/
 
a
v
o
i
d
i
n
g
 
t
h
e
 
p
e
r
-
c
a
l
l
 
s
t
r
i
n
g
 
r
o
u
n
d
-
t
r
i
p
 
+
 
h
a
s
h
 
l
o
o
k
u
p
 
o
f
 
n
a
m
e
 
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
 
H
a
s
h
,
 
D
e
b
u
g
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
 
s
t
r
u
c
t
 
T
y
p
e
H
a
n
d
l
e
(
p
u
b
 
u
3
2
)
;
/
/
/
 
O
(
1
)
 
i
n
d
e
x
 
i
n
t
o
 
a
 
`
R
u
l
e
S
e
t
`
'
s
 
w
e
a
p
o
n
s
,
 
w
h
i
c
h
 
[
`
R
u
l
e
S
e
t
:
:
w
e
a
p
o
n
_
h
a
n
d
l
e
`
]
/
/
/
 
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
a
m
e
 
t
o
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
 
D
e
b
u
g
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
 
W
e
a
p
o
n
H
a
n
d
l
e
(
u
3
2
)
;
/
/
/
 
O
(
1
)
 
i
n
d
e
x
 
i
n
t
o
 
a
 
`
R
u
l
e
S
e
t
`
'
s
 
w
a
r
h
e
a
d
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
 
D
e
b
u
g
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
r
h
e
a
d
H
a
n
d
l
e
(
u
3
2
)
;
/
/
/
 
O
(
1
)
 
i
n
d
e
x
 
i
n
t
o
 
a
 
`
R
u
l
e
S
e
t
`
'
s
 
p
r
o
j
e
c
t
i
l
e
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
 
D
e
b
u
g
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
 
P
r
o
j
e
c
t
i
l
e
H
a
n
d
l
e
(
u
3
2
)
;
/
/
/
 
A
 
w
e
a
p
o
n
'
s
 
`
W
a
r
h
e
a
d
=
`
 
a
n
d
 
`
P
r
o
j
e
c
t
i
l
e
=
`
 
t
y
p
e
s
,
 
w
h
i
c
h
 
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
/
 
W
e
a
p
o
n
T
y
p
e
C
l
a
s
s
 
h
o
l
d
s
 
a
s
 
p
o
i
n
t
e
r
s
 
(
`
+
0
x
A
C
`
,
 
`
+
0
x
A
0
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
 
o
n
c
e
 
b
y
/
/
/
 
t
h
e
 
s
e
t
 
t
h
a
t
 
h
o
l
d
s
 
t
h
e
 
w
e
a
p
o
n
 
(
[
`
R
u
l
e
S
e
t
:
:
r
e
s
o
l
v
e
_
h
a
n
d
l
e
s
`
]
)
,
 
s
o
/
/
/
 
p
e
r
-
s
h
o
t
 
r
e
a
d
s
 
s
k
i
p
 
h
a
s
h
i
n
g
 
t
h
e
 
n
a
m
e
s
.
 
D
e
r
i
v
e
d
:
 
n
e
v
e
r
 
h
a
s
h
e
d
 
o
r
/
/
/
 
s
e
r
i
a
l
i
z
e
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
 
W
e
a
p
o
n
P
a
r
t
s
 
{
 
 
 
 
/
/
/
 
T
h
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
 
s
e
t
'
s
 
s
e
r
i
a
l
;
 
0
 
f
o
r
 
a
 
w
e
a
p
o
n
 
n
o
 
s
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
.
 
 
 
 
r
u
l
e
s
_
s
e
r
i
a
l
:
 
u
6
4
,
 
 
 
 
w
a
r
h
e
a
d
:
 
O
p
t
i
o
n
<
W
a
r
h
e
a
d
H
a
n
d
l
e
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
l
e
:
 
O
p
t
i
o
n
<
P
r
o
j
e
c
t
i
l
e
H
a
n
d
l
e
>
,
}
/
/
/
 
A
 
w
e
a
p
o
n
 
n
a
m
e
 
a
s
 
o
n
e
 
`
R
u
l
e
S
e
t
`
 
r
e
s
o
l
v
e
d
 
i
t
 
(
[
`
R
u
l
e
S
e
t
:
:
w
e
a
p
o
n
_
h
a
n
d
l
e
`
]
)
.
/
/
/
 
[
`
R
u
l
e
S
e
t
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
w
e
a
p
o
n
`
]
 
r
e
a
d
s
 
t
h
e
 
h
a
n
d
l
e
 
o
n
l
y
 
i
n
 
t
h
a
t
 
s
e
t
 
a
n
d
 
l
o
o
k
s
/
/
/
 
t
h
e
 
n
a
m
e
 
u
p
 
a
n
y
w
h
e
r
e
 
e
l
s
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
 
D
e
b
u
g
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
 
R
e
s
o
l
v
e
d
W
e
a
p
o
n
 
{
 
 
 
 
/
/
/
 
T
h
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
 
s
e
t
'
s
 
s
e
r
i
a
l
;
 
0
,
 
w
h
i
c
h
 
n
o
 
s
e
t
 
h
a
s
,
 
w
h
e
n
 
u
n
r
e
s
o
l
v
e
d
.
 
 
 
 
r
u
l
e
s
_
s
e
r
i
a
l
:
 
u
6
4
,
 
 
 
 
h
a
n
d
l
e
:
 
O
p
t
i
o
n
<
W
e
a
p
o
n
H
a
n
d
l
e
>
,
}
/
/
/
 
T
h
e
 
w
e
a
p
o
n
s
 
a
 
t
y
p
e
'
s
 
r
e
c
o
r
d
s
 
n
a
m
e
 
—
 
`
W
e
a
p
o
n
[
]
`
,
 
`
E
l
i
t
e
W
e
a
p
o
n
[
]
`
,
/
/
/
 
`
O
c
c
u
p
y
W
e
a
p
o
n
=
`
 
a
n
d
 
`
E
l
i
t
e
O
c
c
u
p
y
W
e
a
p
o
n
=
`
 
—
 
r
e
s
o
l
v
e
d
 
o
n
c
e
 
b
y
 
t
h
e
 
s
e
t
 
t
h
a
t
/
/
/
 
b
u
i
l
t
 
t
h
e
 
t
y
p
e
 
(
[
`
R
u
l
e
S
e
t
:
:
r
e
s
o
l
v
e
_
h
a
n
d
l
e
s
`
]
)
,
 
s
o
 
p
e
r
-
o
b
j
e
c
t
 
r
e
a
d
s
/
/
/
 
s
k
i
p
 
h
a
s
h
i
n
g
 
t
h
e
 
n
a
m
e
.
 
D
e
r
i
v
e
d
:
 
n
e
v
e
r
 
h
a
s
h
e
d
 
o
r
 
s
e
r
i
a
l
i
z
e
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
 
s
t
r
u
c
t
 
T
y
p
e
W
e
a
p
o
n
s
 
{
 
 
 
 
/
/
/
 
T
h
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
 
s
e
t
'
s
 
s
e
r
i
a
l
;
 
0
 
f
o
r
 
a
 
t
y
p
e
 
n
o
 
s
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
.
 
 
 
 
r
u
l
e
s
_
s
e
r
i
a
l
:
 
u
6
4
,
 
 
 
 
b
a
s
e
:
 
B
o
x
<
[
O
p
t
i
o
n
<
W
e
a
p
o
n
H
a
n
d
l
e
>
]
>
,
 
 
 
 
e
l
i
t
e
:
 
B
o
x
<
[
O
p
t
i
o
n
<
W
e
a
p
o
n
H
a
n
d
l
e
>
]
>
,
 
 
 
 
/
/
/
 
`
O
c
c
u
p
y
W
e
a
p
o
n
=
`
,
 
t
h
e
n
 
`
E
l
i
t
e
O
c
c
u
p
y
W
e
a
p
o
n
=
`
.
 
 
 
 
o
c
c
u
p
y
:
 
[
O
p
t
i
o
n
<
W
e
a
p
o
n
H
a
n
d
l
e
>
;
 
2
]
,
}
i
m
p
l
 
T
y
p
e
W
e
a
p
o
n
s
 
{
 
 
 
 
/
/
/
 
T
h
e
 
b
a
s
e
 
o
r
,
 
`
e
l
i
t
e
`
,
 
t
h
e
 
e
l
i
t
e
 
r
e
c
o
r
d
 
a
t
 
`
i
n
d
e
x
`
.
 
 
 
 
#
[
i
n
l
i
n
e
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
l
o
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
 
e
l
i
t
e
:
 
b
o
o
l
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
W
e
a
p
o
n
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
l
o
t
s
 
=
 
i
f
 
e
l
i
t
e
 
{
 
&
s
e
l
f
.
e
l
i
t
e
 
}
 
e
l
s
e
 
{
 
&
s
e
l
f
.
b
a
s
e
 
}
;
 
 
 
 
 
 
 
 
R
e
s
o
l
v
e
d
W
e
a
p
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
_
s
e
r
i
a
l
:
 
s
e
l
f
.
r
u
l
e
s
_
s
e
r
i
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
n
d
l
e
:
 
s
l
o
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
c
o
p
i
e
d
(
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
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
`
O
c
c
u
p
y
W
e
a
p
o
n
=
`
 
o
r
,
 
`
e
l
i
t
e
`
,
 
`
E
l
i
t
e
O
c
c
u
p
y
W
e
a
p
o
n
=
`
.
 
 
 
 
#
[
i
n
l
i
n
e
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
 
o
c
c
u
p
y
(
&
s
e
l
f
,
 
e
l
i
t
e
:
 
b
o
o
l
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
W
e
a
p
o
n
 
{
 
 
 
 
 
 
 
 
R
e
s
o
l
v
e
d
W
e
a
p
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
_
s
e
r
i
a
l
:
 
s
e
l
f
.
r
u
l
e
s
_
s
e
r
i
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
h
a
n
d
l
e
:
 
s
e
l
f
.
o
c
c
u
p
y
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
e
l
i
t
e
)
]
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
A
 
`
D
e
b
r
i
s
T
y
p
e
s
=
`
 
l
i
s
t
,
 
a
 
T
e
c
h
n
o
T
y
p
e
'
s
 
o
r
 
a
 
w
a
r
h
e
a
d
'
s
,
 
a
s
 
t
h
e
 
s
e
t
 
t
h
a
t
/
/
/
 
b
u
i
l
t
 
i
t
 
r
e
s
o
l
v
e
d
 
i
t
s
 
n
a
m
e
s
 
t
o
 
`
[
V
o
x
e
l
A
n
i
m
s
]
`
 
t
y
p
e
s
/
/
/
 
(
[
`
R
u
l
e
S
e
t
:
:
r
e
s
o
l
v
e
_
h
a
n
d
l
e
s
`
]
)
:
 
l
i
s
t
 
o
r
d
e
r
 
k
e
p
t
,
 
`
N
o
n
e
`
 
f
o
r
 
a
 
n
a
m
e
 
n
o
/
/
/
 
`
[
V
o
x
e
l
A
n
i
m
s
]
`
 
s
e
c
t
i
o
n
 
h
a
s
,
 
s
o
 
a
 
d
e
a
t
h
 
o
r
 
a
 
h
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
 
i
d
s
 
w
i
t
h
o
u
t
/
/
/
 
h
a
s
h
i
n
g
 
a
 
n
a
m
e
 
(
[
`
R
u
l
e
S
e
t
:
:
o
b
j
e
c
t
_
d
e
b
r
i
s
_
t
y
p
e
s
`
]
,
/
/
/
 
[
`
R
u
l
e
S
e
t
:
:
w
a
r
h
e
a
d
_
d
e
b
r
i
s
_
t
y
p
e
s
`
]
)
.
 
D
e
r
i
v
e
d
:
 
n
e
v
e
r
 
h
a
s
h
e
d
 
o
r
 
s
e
r
i
a
l
i
z
e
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
e
s
o
l
v
e
d
D
e
b
r
i
s
 
{
 
 
 
 
/
/
/
 
T
h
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
 
s
e
t
'
s
 
s
e
r
i
a
l
;
 
0
 
f
o
r
 
a
 
l
i
s
t
 
n
o
 
s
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
.
 
 
 
 
r
u
l
e
s
_
s
e
r
i
a
l
:
 
u
6
4
,
 
 
 
 
t
y
p
e
s
:
 
B
o
x
<
[
O
p
t
i
o
n
<
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
>
]
>
,
}
/
/
/
 
`
i
d
`
 
a
s
 
t
h
e
 
u
p
p
e
r
c
a
s
e
 
k
e
y
 
t
h
e
 
t
y
p
e
 
n
a
m
e
 
i
n
d
e
x
e
s
 
h
o
l
d
:
 
t
h
e
 
n
a
m
e
 
i
t
s
e
l
f
/
/
/
 
u
n
l
e
s
s
 
i
t
 
h
a
s
 
a
 
l
o
w
e
r
c
a
s
e
 
l
e
t
t
e
r
.
 
R
e
t
a
i
l
 
t
y
p
e
 
n
a
m
e
s
 
a
r
e
 
u
p
p
e
r
c
a
s
e
,
 
s
o
 
a
/
/
/
 
l
o
o
k
u
p
 
b
y
 
n
a
m
e
 
r
a
r
e
l
y
 
c
o
p
i
e
s
 
i
t
.
f
n
 
u
p
p
e
r
_
n
a
m
e
_
k
e
y
(
i
d
:
 
&
s
t
r
)
 
-
>
 
s
t
d
:
:
b
o
r
r
o
w
:
:
C
o
w
<
'
_
,
 
s
t
r
>
 
{
 
 
 
 
i
f
 
i
d
.
b
y
t
e
s
(
)
.
a
n
y
(
|
b
y
t
e
|
 
b
y
t
e
.
i
s
_
a
s
c
i
i
_
l
o
w
e
r
c
a
s
e
(
)
)
 
{
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
N
A
M
E
_
K
E
Y
_
C
O
P
I
E
S
.
w
i
t
h
(
|
c
o
u
n
t
|
 
c
o
u
n
t
.
s
e
t
(
c
o
u
n
t
.
g
e
t
(
)
 
+
 
1
)
)
;
 
 
 
 
 
 
 
 
s
t
d
:
:
b
o
r
r
o
w
:
:
C
o
w
:
:
O
w
n
e
d
(
i
d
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
)
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
s
t
d
:
:
b
o
r
r
o
w
:
:
C
o
w
:
:
B
o
r
r
o
w
e
d
(
i
d
)
 
 
 
 
}
}
/
/
/
 
A
 
v
a
l
u
e
 
f
o
r
 
e
a
c
h
 
t
y
p
e
 
n
a
m
e
 
o
f
 
t
h
e
 
f
o
u
r
 
n
a
t
i
v
e
 
T
e
c
h
n
o
T
y
p
e
 
a
r
r
a
y
s
:
 
o
n
e
/
/
/
 
u
p
p
e
r
c
a
s
e
-
k
e
y
e
d
 
[
`
L
o
o
k
u
p
M
a
p
`
]
 
p
e
r
 
a
r
r
a
y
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
 
n
a
m
e
 
i
t
/
/
/
 
i
s
 
g
i
v
e
n
 
(
[
`
u
p
p
e
r
_
n
a
m
e
_
k
e
y
`
]
)
 
a
n
d
 
h
a
s
h
e
s
 
i
t
 
o
n
c
e
 
w
i
t
h
 
t
h
e
 
c
h
e
a
p
 
h
a
s
h
e
r
.
/
/
/
 
O
n
l
y
 
l
o
o
k
e
d
 
u
p
,
 
n
e
v
e
r
 
w
a
l
k
e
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
)
]
s
t
r
u
c
t
 
C
a
t
e
g
o
r
y
I
n
d
e
x
<
V
>
(
[
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
V
>
;
 
4
]
)
;
i
m
p
l
<
V
>
 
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
 
C
a
t
e
g
o
r
y
I
n
d
e
x
<
V
>
 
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
(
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
)
 
 
 
 
}
}
i
m
p
l
<
V
:
 
C
o
p
y
>
 
C
a
t
e
g
o
r
y
I
n
d
e
x
<
V
>
 
{
 
 
 
 
f
n
 
a
r
r
a
y
(
&
s
e
l
f
,
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
)
 
-
>
 
&
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
V
>
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
0
[
S
e
l
f
:
:
s
l
o
t
(
c
a
t
e
g
o
r
y
)
]
 
 
 
 
}
 
 
 
 
f
n
 
s
l
o
t
(
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
c
a
t
e
g
o
r
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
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
I
n
f
a
n
t
r
y
 
=
>
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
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
V
e
h
i
c
l
e
 
=
>
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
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
 
=
>
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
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
B
u
i
l
d
i
n
g
 
=
>
 
3
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
v
a
l
u
e
 
o
f
 
`
i
d
`
 
i
n
 
`
c
a
t
e
g
o
r
y
`
'
s
 
a
r
r
a
y
,
 
i
g
n
o
r
i
n
g
 
A
S
C
I
I
 
c
a
s
e
.
 
 
 
 
f
n
 
g
e
t
(
&
s
e
l
f
,
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
i
d
:
 
&
s
t
r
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
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
a
r
r
a
y
(
c
a
t
e
g
o
r
y
)
.
g
e
t
(
&
*
u
p
p
e
r
_
n
a
m
e
_
k
e
y
(
i
d
)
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
 
 
 
 
}
 
 
 
 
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
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
i
d
:
 
&
s
t
r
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
g
e
t
(
c
a
t
e
g
o
r
y
,
 
i
d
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
 
 
 
 
f
n
 
i
n
s
e
r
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
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
i
d
:
 
&
s
t
r
,
 
v
a
l
u
e
:
 
V
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
0
[
S
e
l
f
:
:
s
l
o
t
(
c
a
t
e
g
o
r
y
)
]
.
i
n
s
e
r
t
(
i
d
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
 
v
a
l
u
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
 
v
a
l
u
e
 
o
f
 
`
i
d
`
,
 
a
f
t
e
r
 
g
i
v
i
n
g
 
i
t
 
`
v
a
l
u
e
`
 
i
f
 
i
t
 
h
a
d
 
n
o
n
e
.
 
 
 
 
f
n
 
g
e
t
_
o
r
_
i
n
s
e
r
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
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
i
d
:
 
&
s
t
r
,
 
v
a
l
u
e
:
 
V
)
 
-
>
 
V
 
{
 
 
 
 
 
 
 
 
*
s
e
l
f
.
0
[
S
e
l
f
:
:
s
l
o
t
(
c
a
t
e
g
o
r
y
)
]
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
r
y
(
i
d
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
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
r
_
i
n
s
e
r
t
(
v
a
l
u
e
)
 
 
 
 
}
}
/
/
/
 
M
a
s
t
e
r
 
c
o
n
t
a
i
n
e
r
 
f
o
r
 
a
l
l
 
g
a
m
e
 
d
a
t
a
 
p
a
r
s
e
d
 
f
r
o
m
 
r
u
l
e
s
.
i
n
i
.
/
/
/
/
/
/
 
N
a
m
e
 
l
o
o
k
u
p
s
 
a
r
e
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
(
m
a
t
c
h
i
n
g
 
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
 
f
i
n
d
-
o
r
-
a
l
l
o
c
a
t
e
)
,
/
/
/
 
r
e
s
o
l
v
e
d
 
v
i
a
 
`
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
`
/
`
o
b
j
e
c
t
_
b
y
_
h
a
n
d
l
e
`
.
 
T
h
e
 
s
i
m
/
 
m
o
d
u
l
e
 
u
s
e
s
 
R
u
l
e
S
e
t
/
/
/
 
t
o
 
l
o
o
k
 
u
p
 
c
o
s
t
s
,
 
s
p
e
e
d
s
,
 
w
e
a
p
o
n
s
,
 
a
n
d
 
p
r
e
r
e
q
u
i
s
i
t
e
s
 
f
o
r
 
e
v
e
r
y
 
g
a
m
e
 
a
c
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
 
T
e
s
t
s
 
m
a
y
 
c
l
o
n
e
 
a
 
s
e
t
 
t
o
 
r
e
u
s
e
 
o
n
e
 
r
e
t
a
i
l
 
l
o
a
d
;
 
a
 
c
l
o
n
e
 
k
e
e
p
s
 
t
h
e
 
s
e
r
i
a
l
/
/
/
 
u
n
t
i
l
 
[
`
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
f
r
e
s
h
_
s
e
r
i
a
l
`
]
 
g
i
v
e
s
 
i
t
 
i
t
s
 
o
w
n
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
)
]
#
[
c
f
g
_
a
t
t
r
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
,
 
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
)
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
 
R
u
l
e
S
e
t
 
{
 
 
 
 
/
/
/
 
A
l
l
 
g
a
m
e
 
o
b
j
e
c
t
s
 
i
n
 
r
e
g
i
s
t
r
y
 
i
n
s
e
r
t
i
o
n
 
o
r
d
e
r
,
 
i
n
d
e
x
e
d
 
b
y
 
`
T
y
p
e
H
a
n
d
l
e
`
.
 
 
 
 
o
b
j
e
c
t
_
l
i
s
t
:
 
V
e
c
<
O
b
j
e
c
t
T
y
p
e
>
,
 
 
 
 
/
/
/
 
U
p
p
e
r
c
a
s
e
 
t
y
p
e
 
I
D
 
→
 
h
a
n
d
l
e
.
 
U
p
p
e
r
c
a
s
e
 
k
e
y
s
 
g
i
v
e
 
O
(
1
)
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
 
 
 
/
/
/
 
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
,
 
m
a
t
c
h
i
n
g
 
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
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
f
i
n
d
-
o
r
-
a
l
l
o
c
a
t
e
.
 
 
 
 
o
b
j
e
c
t
_
i
n
d
e
x
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
T
y
p
e
H
a
n
d
l
e
>
,
 
 
 
 
/
/
/
 
D
i
s
t
i
n
c
t
 
f
o
r
 
e
v
e
r
y
 
`
R
u
l
e
S
e
t
`
 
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
u
i
l
d
s
,
 
s
o
 
a
 
c
a
c
h
e
 
o
f
 
t
h
i
s
 
 
 
 
/
/
/
 
s
e
t
'
s
 
h
a
n
d
l
e
s
 
c
a
n
 
t
e
l
l
 
i
t
 
f
r
o
m
 
a
n
o
t
h
e
r
 
s
e
t
 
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
r
i
a
l
`
]
)
.
 
 
 
 
s
e
r
i
a
l
:
 
u
6
4
,
 
 
 
 
/
/
/
 
E
v
e
r
y
 
s
o
u
n
d
 
n
a
m
e
 
t
h
e
 
s
e
t
'
s
 
f
i
e
l
d
s
 
h
o
l
d
,
 
a
s
 
t
h
e
 
C
o
p
y
 
i
d
s
 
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
 
 
 
 
/
/
/
 
c
a
r
r
y
.
 
K
e
p
t
 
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
u
l
a
t
i
o
n
'
s
 
i
n
t
e
r
n
e
r
 
(
[
`
S
o
u
n
d
N
a
m
e
s
`
]
)
.
 
 
 
 
s
o
u
n
d
_
n
a
m
e
s
:
 
S
o
u
n
d
N
a
m
e
s
,
 
 
 
 
/
/
/
 
P
e
r
-
n
a
t
i
v
e
-
r
e
g
i
s
t
r
y
 
i
d
e
n
t
i
t
y
 
a
u
t
h
o
r
i
t
y
.
 
U
n
l
i
k
e
 
t
h
e
 
b
r
o
a
d
 
l
o
o
k
u
p
 
a
b
o
v
e
,
 
 
 
 
/
/
/
 
t
h
i
s
 
r
e
t
a
i
n
s
 
d
i
s
t
i
n
c
t
 
t
y
p
e
s
 
w
h
e
n
 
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
c
u
s
t
o
m
 
r
u
l
e
s
 
l
i
s
t
 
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
 
I
D
 
i
n
 
m
o
r
e
 
t
h
a
n
 
o
n
e
 
c
a
t
e
g
o
r
y
.
 
 
 
 
o
b
j
e
c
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
i
n
d
e
x
:
 
C
a
t
e
g
o
r
y
I
n
d
e
x
<
T
y
p
e
H
a
n
d
l
e
>
,
 
 
 
 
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
f
 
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
 
o
w
n
e
r
'
s
 
g
l
o
b
a
l
 
T
e
c
h
n
o
T
y
p
e
 
a
r
r
a
y
.
 
 
 
 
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
o
r
 
o
r
d
e
r
 
c
a
n
 
i
n
t
e
r
l
e
a
v
e
 
c
a
t
e
g
o
r
i
e
s
 
a
c
r
o
s
s
 
l
a
z
y
 
a
l
l
o
c
a
t
i
o
n
s
 
 
 
 
/
/
/
 
a
n
d
 
l
a
t
e
r
 
R
u
l
e
s
 
p
a
s
s
e
s
;
 
i
t
 
i
s
 
n
o
t
 
T
Y
P
E
_
R
E
G
I
S
T
R
I
E
S
 
o
r
d
e
r
.
 
A
n
 
a
b
s
e
n
t
 
 
 
 
/
/
/
 
h
a
n
d
l
e
 
r
e
c
o
r
d
s
 
a
 
n
a
t
i
v
e
 
s
l
o
t
 
t
h
e
 
o
l
d
e
r
 
n
a
m
e
-
b
a
s
e
d
 
o
b
j
e
c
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
 
 
 
 
/
/
/
 
c
a
n
n
o
t
 
r
e
p
r
e
s
e
n
t
 
u
n
i
q
u
e
l
y
,
 
s
o
 
e
x
a
c
t
 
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
i
l
e
n
t
l
y
 
a
l
i
a
s
 
i
t
.
 
 
 
 
n
a
t
i
v
e
_
t
e
c
h
n
o
_
t
y
p
e
_
o
r
d
e
r
:
 
V
e
c
<
(
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
S
t
r
i
n
g
,
 
O
p
t
i
o
n
<
T
y
p
e
H
a
n
d
l
e
>
)
>
,
 
 
 
 
/
/
/
 
U
p
p
e
r
c
a
s
e
 
I
D
 
→
 
t
h
e
 
f
i
r
s
t
 
[
`
S
e
l
f
:
:
n
a
t
i
v
e
_
t
e
c
h
n
o
_
t
y
p
e
_
o
r
d
e
r
`
]
 
s
l
o
t
 
o
f
 
 
 
 
/
/
/
 
t
h
a
t
 
I
D
 
i
g
n
o
r
i
n
g
 
A
S
C
I
I
 
c
a
s
e
:
 
[
`
S
e
l
f
:
:
a
r
e
s
_
f
i
n
d
_
t
e
c
h
n
o
_
t
y
p
e
`
]
'
s
 
a
n
s
w
e
r
,
 
 
 
 
/
/
/
 
b
u
i
l
t
 
w
i
t
h
 
t
h
e
 
o
r
d
e
r
 
a
n
d
 
n
e
v
e
r
 
c
h
a
n
g
e
d
.
 
 
 
 
a
r
e
s
_
t
e
c
h
n
o
_
t
y
p
e
_
f
i
r
s
t
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
u
s
i
z
e
>
,
 
 
 
 
/
/
/
 
C
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
i
d
e
n
t
i
t
y
 
o
f
 
e
a
c
h
 
t
y
p
e
 
i
n
 
t
h
e
 
f
o
u
r
 
n
a
t
i
v
e
 
T
e
c
h
n
o
T
y
p
e
 
 
 
 
/
/
/
 
r
e
g
i
s
t
r
i
e
s
 
t
o
 
i
t
s
 
o
r
d
e
r
e
d
 
a
r
r
a
y
 
i
n
d
e
x
 
(
`
+
0
x
D
F
8
`
)
.
 
 
 
 
t
y
p
e
_
a
r
r
a
y
_
i
n
d
i
c
e
s
:
 
C
a
t
e
g
o
r
y
I
n
d
e
x
<
i
3
2
>
,
 
 
 
 
/
/
/
 
A
l
l
 
w
e
a
p
o
n
s
'
 
h
a
n
d
l
e
s
 
i
n
d
e
x
e
d
 
b
y
 
I
D
 
(
e
.
g
.
,
 
"
1
0
5
m
m
"
 
→
 
i
t
s
 
 
 
 
/
/
/
 
`
w
e
a
p
o
n
_
t
y
p
e
s
`
 
i
n
d
e
x
)
.
 
B
u
i
l
t
 
o
n
c
e
 
w
i
t
h
 
t
h
e
 
s
e
t
,
 
n
e
v
e
r
 
c
h
a
n
g
e
d
.
 
 
 
 
w
e
a
p
o
n
s
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
W
e
a
p
o
n
H
a
n
d
l
e
>
,
 
 
 
 
/
/
/
 
T
h
e
 
w
e
a
p
o
n
s
 
`
w
e
a
p
o
n
s
`
 
i
n
d
e
x
e
s
,
 
o
n
e
 
p
e
r
 
k
e
y
.
 
 
 
 
w
e
a
p
o
n
_
t
y
p
e
s
:
 
V
e
c
<
W
e
a
p
o
n
T
y
p
e
>
,
 
 
 
 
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
 
f
r
o
m
 
t
h
e
 
o
n
e
 
p
r
o
c
e
s
s
e
d
 
n
a
t
i
v
e
 
W
e
a
p
o
n
 
f
a
m
i
l
y
,
 
i
n
 
a
l
l
o
c
a
t
i
o
n
 
 
 
 
/
/
/
 
o
r
d
e
r
.
 
T
h
e
 
b
o
o
l
 
a
d
m
i
t
s
 
o
n
l
y
 
s
l
o
t
s
 
w
h
o
s
e
 
W
e
a
p
o
n
/
W
a
r
h
e
a
d
 
s
t
o
r
e
d
 
I
D
s
 
m
a
p
 
 
 
 
/
/
/
 
u
n
a
m
b
i
g
u
o
u
s
l
y
 
i
n
t
o
 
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
a
m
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
 
R
e
b
u
i
l
t
 
w
i
t
h
 
R
u
l
e
s
;
 
 
 
 
/
/
/
 
i
t
 
n
e
v
e
r
 
a
l
l
o
c
a
t
e
s
 
o
r
 
m
u
t
a
t
e
s
 
T
y
p
e
 
s
t
a
t
e
 
(
s
e
e
 
i
s
s
u
e
1
7
8
4
)
.
 
 
 
 
w
e
a
p
o
n
_
a
r
r
a
y
:
 
V
e
c
<
(
S
t
r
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
,
 
 
 
 
/
/
/
 
A
l
l
 
w
a
r
h
e
a
d
s
'
 
h
a
n
d
l
e
s
 
i
n
d
e
x
e
d
 
b
y
 
I
D
 
(
e
.
g
.
,
 
"
A
P
"
 
→
 
i
t
s
 
 
 
 
/
/
/
 
`
w
a
r
h
e
a
d
_
t
y
p
e
s
`
 
i
n
d
e
x
)
.
 
B
u
i
l
t
 
o
n
c
e
 
w
i
t
h
 
t
h
e
 
s
e
t
,
 
n
e
v
e
r
 
c
h
a
n
g
e
d
.
 
 
 
 
w
a
r
h
e
a
d
s
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
W
a
r
h
e
a
d
H
a
n
d
l
e
>
,
 
 
 
 
/
/
/
 
T
h
e
 
w
a
r
h
e
a
d
s
 
`
w
a
r
h
e
a
d
s
`
 
i
n
d
e
x
e
s
,
 
o
n
e
 
p
e
r
 
k
e
y
.
 
 
 
 
w
a
r
h
e
a
d
_
t
y
p
e
s
:
 
V
e
c
<
W
a
r
h
e
a
d
T
y
p
e
>
,
 
 
 
 
/
/
/
 
A
l
l
 
p
r
o
j
e
c
t
i
l
e
s
'
 
h
a
n
d
l
e
s
 
i
n
d
e
x
e
d
 
b
y
 
I
D
 
(
e
.
g
.
,
 
"
I
n
v
i
s
i
b
l
e
L
o
w
"
 
→
 
i
t
s
 
 
 
 
/
/
/
 
`
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
`
 
i
n
d
e
x
)
.
 
B
u
i
l
t
 
o
n
c
e
 
w
i
t
h
 
t
h
e
 
s
e
t
,
 
n
e
v
e
r
 
c
h
a
n
g
e
d
.
 
 
 
 
p
r
o
j
e
c
t
i
l
e
s
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
P
r
o
j
e
c
t
i
l
e
H
a
n
d
l
e
>
,
 
 
 
 
/
/
/
 
T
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
l
e
s
 
`
p
r
o
j
e
c
t
i
l
e
s
`
 
i
n
d
e
x
e
s
,
 
o
n
e
 
p
e
r
 
k
e
y
.
 
 
 
 
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
:
 
V
e
c
<
P
r
o
j
e
c
t
i
l
e
T
y
p
e
>
,
 
 
 
 
/
/
/
 
C
o
u
n
t
r
y
-
l
e
v
e
l
 
r
u
l
e
s
 
i
n
d
e
x
e
d
 
b
y
 
c
o
u
n
t
r
y
/
h
o
u
s
e
 
t
y
p
e
 
I
D
.
 
 
 
 
c
o
u
n
t
r
i
e
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
C
o
u
n
t
r
y
R
u
l
e
s
>
,
 
 
 
 
/
/
/
 
C
o
u
n
t
r
y
 
i
d
e
n
t
i
t
i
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
 
`
[
C
o
u
n
t
r
i
e
s
]
`
 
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
 
o
r
d
e
r
.
 
 
 
 
c
o
u
n
t
r
y
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
U
p
p
e
r
c
a
s
e
 
c
o
u
n
t
r
y
 
i
d
e
n
t
i
t
y
 
-
>
 
s
o
u
r
c
e
-
o
r
d
e
r
 
i
n
d
e
x
;
 
o
n
l
y
 
l
o
o
k
e
d
 
u
p
.
 
 
 
 
c
o
u
n
t
r
y
_
i
n
d
i
c
e
s
:
 
L
o
o
k
u
p
M
a
p
<
S
t
r
i
n
g
,
 
C
o
u
n
t
r
y
I
d
x
>
,
 
 
 
 
/
/
/
 
S
i
d
e
 
i
d
e
n
t
i
t
i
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
 
`
[
S
i
d
e
s
]
`
 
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
 
o
r
d
e
r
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
 
 
 
 
/
/
/
 
s
i
d
e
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
 
l
a
t
e
r
 
b
y
 
a
 
p
e
r
-
c
o
u
n
t
r
y
 
`
S
i
d
e
=
`
 
o
v
e
r
r
i
d
e
.
 
 
 
 
s
i
d
e
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
C
o
m
m
a
n
d
e
r
 
p
e
r
s
o
n
a
l
i
t
i
e
s
 
f
r
o
m
 
`
[
A
I
P
e
r
s
o
n
a
l
i
t
i
e
s
]
`
,
 
i
n
 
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
 
o
r
d
e
r
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
E
m
p
t
y
 
f
o
r
 
e
v
e
r
y
 
r
u
l
e
s
 
s
e
t
 
w
i
t
h
o
u
t
 
t
h
a
t
 
s
e
c
t
i
o
n
 
—
 
w
h
i
c
h
 
i
s
 
a
l
l
 
r
e
t
a
i
l
 
 
 
 
/
/
/
 
d
a
t
a
 
—
 
a
n
d
 
a
n
 
e
m
p
t
y
 
c
a
t
a
l
o
g
 
i
s
 
w
h
a
t
 
k
e
e
p
s
 
t
h
e
 
f
e
a
t
u
r
e
 
e
n
t
i
r
e
l
y
 
i
n
e
r
t
.
 
 
 
 
p
e
r
s
o
n
a
l
i
t
i
e
s
:
 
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
p
e
r
s
o
n
a
l
i
t
y
:
:
P
e
r
s
o
n
a
l
i
t
y
C
a
t
a
l
o
g
,
 
 
 
 
/
/
/
 
`
[
C
o
m
m
a
n
d
e
r
F
e
e
d
b
a
c
k
]
`
:
 
t
h
e
 
t
a
l
k
i
n
g
-
h
e
a
d
 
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
 
s
w
i
t
c
h
e
s
,
 
n
e
x
t
 
t
o
 
 
 
 
/
/
/
 
t
h
e
 
p
e
r
s
o
n
a
l
i
t
i
e
s
 
t
h
e
y
 
g
o
v
e
r
n
.
 
 
 
 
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
p
e
r
s
o
n
a
l
i
t
y
:
:
C
o
m
m
a
n
d
e
r
F
e
e
d
b
a
c
k
R
u
l
e
s
,
 
 
 
 
/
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
 
p
e
r
-
c
o
u
n
t
r
y
 
s
c
o
r
e
-
p
a
g
e
 
m
u
s
i
c
 
a
n
d
 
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
s
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
E
m
p
t
y
 
f
o
r
 
e
v
e
r
y
 
r
u
l
e
s
 
s
e
t
 
w
i
t
h
o
u
t
 
t
h
a
t
 
s
e
c
t
i
o
n
 
—
 
w
h
i
c
h
 
i
s
 
a
l
l
 
r
e
t
a
i
l
 
 
 
 
/
/
/
 
d
a
t
a
 
—
 
a
n
d
 
a
n
 
e
m
p
t
y
 
c
a
t
a
l
o
g
 
l
e
a
v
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
 
a
n
d
 
t
h
e
 
n
a
t
i
v
e
 
`
S
C
O
R
E
`
 
 
 
 
/
/
/
 
t
h
e
m
e
 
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
:
 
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
C
a
t
a
l
o
g
,
 
 
 
 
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
f
 
t
h
e
 
l
i
v
e
 
S
i
d
e
E
x
t
 
o
w
n
e
r
,
 
i
n
 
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
 
 
 
 
/
/
/
 
a
r
r
a
y
 
o
r
d
e
r
 
a
s
 
s
i
d
e
_
i
d
s
.
 
R
e
b
u
i
l
t
 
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
 
P
r
o
c
e
s
s
/
r
e
s
e
t
/
s
a
v
e
 
r
e
s
t
o
r
e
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
 
R
u
l
e
s
 
w
e
r
e
 
r
e
a
d
 
t
h
e
 
s
t
o
c
k
 
w
a
y
,
 
w
h
i
c
h
 
a
l
l
o
c
a
t
e
s
 
n
o
 
S
i
d
e
E
x
t
.
 
 
 
 
s
i
d
e
_
e
x
t
e
n
s
i
o
n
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
r
u
l
e
s
:
:
a
r
e
s
_
s
i
d
e
_
e
x
t
e
n
s
i
o
n
:
:
A
r
e
s
S
i
d
e
E
x
t
e
n
s
i
o
n
>
,
 
 
 
 
/
/
/
 
U
p
p
e
r
c
a
s
e
 
s
i
d
e
 
i
d
e
n
t
i
t
y
 
-
>
 
s
o
u
r
c
e
-
o
r
d
e
r
 
i
n
d
e
x
.
 
 
 
 
s
i
d
e
_
i
n
d
i
c
e
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
S
i
d
e
I
d
x
>
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
S
O
M
E
S
I
D
E
]
 
S
i
d
e
b
a
r
.
G
D
I
P
o
s
i
t
i
o
n
s
=
`
,
 
i
n
 
`
[
S
i
d
e
s
]
`
 
o
r
d
e
r
.
 
 
 
 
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
 
s
i
d
e
 
d
e
f
a
u
l
t
s
 
t
o
 
G
D
I
 
p
o
s
i
t
i
o
n
s
;
 
a
l
l
 
o
t
h
e
r
s
 
d
e
f
a
u
l
t
 
t
o
 
t
h
e
 
 
 
 
/
/
/
 
N
O
D
 
t
a
b
l
e
.
 
U
n
l
i
k
e
 
S
i
d
e
E
x
t
+
8
8
 
t
h
i
s
 
i
s
 
r
e
a
d
 
i
n
 
s
t
o
c
k
 
g
a
m
e
s
 
t
o
o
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
h
o
b
o
s
"
)
]
 
 
 
 
s
i
d
e
_
g
d
i
_
p
o
s
i
t
i
o
n
s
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
 
P
h
o
b
o
s
 
`
[
G
l
o
b
a
l
C
o
n
t
r
o
l
s
]
`
/
`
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
`
 
s
w
i
t
c
h
e
s
 
f
o
r
 
t
h
e
 
l
e
f
t
 
 
 
 
/
/
/
 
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
 
s
i
d
e
b
a
r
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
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
p
h
o
b
o
s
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
:
:
S
u
p
e
r
W
e
a
p
o
n
S
i
d
e
b
a
r
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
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
 
S
e
l
e
c
t
i
o
n
F
l
a
s
h
D
u
r
a
t
i
o
n
=
`
:
 
f
r
a
m
e
s
 
a
 
n
e
w
l
y
 
s
e
l
e
c
t
e
d
 
 
 
 
/
/
/
 
T
e
c
h
n
o
 
f
l
a
s
h
e
s
 
f
o
r
;
 
0
 
d
i
s
a
b
l
e
s
 
i
t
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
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
f
l
a
s
h
:
 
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
p
h
o
b
o
s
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
f
l
a
s
h
:
:
S
e
l
e
c
t
i
o
n
F
l
a
s
h
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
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
 
F
l
y
N
o
W
o
b
b
l
e
s
=
`
:
 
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
 
a
 
T
e
c
h
n
o
T
y
p
e
'
s
 
o
w
n
 
 
 
 
/
/
/
 
`
F
l
y
N
o
W
o
b
b
l
e
s
`
 
o
v
e
r
r
i
d
e
s
.
 
`
N
o
n
e
`
 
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
 
r
u
l
e
,
 
w
h
e
r
e
 
 
 
 
/
/
/
 
`
I
s
D
r
o
p
s
h
i
p
`
 
a
l
o
n
e
 
d
i
s
a
b
l
e
s
 
t
h
e
 
F
l
y
 
w
o
b
b
l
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
h
o
b
o
s
"
)
]
 
 
 
 
f
l
y
_
n
o
_
w
o
b
b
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
b
o
o
l
>
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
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
 
S
h
o
w
P
o
w
e
r
P
l
a
n
t
E
n
h
a
n
c
e
r
R
a
n
g
e
=
`
:
 
t
h
e
 
r
u
l
e
s
 
s
w
i
t
c
h
 
 
 
 
/
/
/
 
f
o
r
 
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
-
t
i
m
e
 
e
n
h
a
n
c
e
r
 
r
i
n
g
s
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
p
o
w
e
r
_
p
l
a
n
t
_
e
n
h
a
n
c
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
r
u
l
e
s
:
:
p
h
o
b
o
s
_
p
o
w
e
r
_
p
l
a
n
t
_
e
n
h
a
n
c
e
r
:
:
P
o
w
e
r
P
l
a
n
t
E
n
h
a
n
c
e
r
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
C
o
m
b
a
t
D
a
m
a
g
e
]
`
 
a
i
r
b
u
r
s
t
/
s
p
l
i
t
s
 
d
e
f
a
u
l
t
s
,
 
c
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
l
e
 
e
m
i
t
t
e
r
'
s
 
n
u
l
l
a
b
l
e
 
t
y
p
e
 
k
e
y
s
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
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
 
p
h
o
b
o
s
_
a
i
r
b
u
r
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
r
u
l
e
s
:
:
p
h
o
b
o
s
_
a
i
r
b
u
r
s
t
:
:
P
h
o
b
o
s
A
i
r
b
u
r
s
t
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
S
I
D
E
]
 
S
u
p
e
r
W
e
a
p
o
n
S
i
d
e
b
a
r
.
*
P
C
X
=
`
 
n
a
m
e
s
,
 
i
n
 
`
[
S
i
d
e
s
]
`
 
o
r
d
e
r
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
h
o
b
o
s
"
)
]
 
 
 
 
s
i
d
e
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
a
r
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
r
u
l
e
s
:
:
p
h
o
b
o
s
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
:
:
S
u
p
e
r
W
e
a
p
o
n
S
i
d
e
b
a
r
S
i
d
e
A
r
t
>
,
 
 
 
 
/
/
/
 
E
f
f
e
c
t
i
v
e
 
s
i
d
e
 
f
o
r
 
e
a
c
h
 
c
o
u
n
t
r
y
 
a
f
t
e
r
 
`
[
S
i
d
e
s
]
`
 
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
 
a
n
d
 
t
h
e
 
 
 
 
/
/
/
 
p
e
r
-
c
o
u
n
t
r
y
 
`
S
i
d
e
=
`
 
o
v
e
r
r
i
d
e
 
h
a
v
e
 
b
o
t
h
 
r
u
n
.
 
 
 
 
c
o
u
n
t
r
y
_
s
i
d
e
s
:
 
V
e
c
<
O
p
t
i
o
n
<
S
i
d
e
I
d
x
>
>
,
 
 
 
 
/
/
/
 
`
[
C
o
l
o
r
s
]
`
 
s
c
h
e
m
e
 
e
n
t
r
i
e
s
 
i
n
 
d
e
c
l
a
r
a
t
i
o
n
 
o
r
d
e
r
,
 
t
h
e
n
 
t
h
e
 
b
u
i
l
t
-
i
n
 
e
x
t
r
a
 
 
 
 
/
/
/
 
l
o
b
b
y
 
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
 
s
e
c
t
i
o
n
 
l
e
a
v
e
s
 
o
u
t
 
 
 
 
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
u
l
e
s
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
c
o
l
o
r
s
`
]
)
.
 
S
o
u
r
c
e
 
o
f
 
t
r
u
t
h
 
f
o
r
 
e
v
e
r
y
 
 
 
 
/
/
/
 
h
o
u
s
e
-
c
o
l
o
r
 
p
r
o
d
u
c
e
r
 
(
l
o
a
d
i
n
g
-
b
a
r
 
b
a
c
k
i
n
g
,
 
l
o
b
b
y
 
s
w
a
t
c
h
,
 
m
a
p
 
`
C
o
l
o
r
=
`
,
 
 
 
 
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
 
s
l
o
t
 
p
r
i
o
r
i
t
y
)
.
 
 
 
 
p
u
b
 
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
C
o
l
o
r
S
c
h
e
m
e
E
n
t
r
y
>
,
 
 
 
 
/
/
/
 
P
e
r
-
`
[
C
o
l
o
r
s
]
`
-
e
n
t
r
y
 
t
e
a
m
-
c
o
l
o
r
 
r
a
m
p
s
 
(
p
a
l
e
t
t
e
 
i
n
d
i
c
e
s
 
1
6
.
.
3
1
)
,
 
b
u
i
l
t
 
o
n
c
e
 
 
 
 
/
/
/
 
f
r
o
m
 
`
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
`
.
 
I
n
d
e
x
e
d
 
b
y
 
`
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
`
 
(
=
 
`
[
C
o
l
o
r
s
]
`
 
e
n
t
r
y
 
 
 
 
/
/
/
 
i
n
d
e
x
)
.
 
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
 
u
n
i
t
/
b
u
i
l
d
i
n
g
 
a
t
l
a
s
 
b
a
k
e
,
 
t
h
e
 
v
o
x
e
l
 
G
P
U
 
r
a
m
p
 
t
e
x
t
u
r
e
,
 
 
 
 
/
/
/
 
r
a
d
a
r
 
d
o
t
s
,
 
t
a
r
g
e
t
 
l
i
n
e
s
,
 
a
n
d
 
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
 
s
c
r
e
e
n
.
 
 
 
 
p
u
b
 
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
:
 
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
R
a
m
p
s
,
 
 
 
 
/
/
/
 
F
i
x
e
d
 
s
o
u
r
c
e
-
o
r
d
e
r
e
d
 
`
[
C
o
l
o
r
A
d
d
]
`
 
s
l
o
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
 
a
s
 
r
a
w
 
R
G
B
5
6
5
 
m
a
g
n
i
t
u
d
e
s
.
 
 
 
 
p
u
b
 
c
o
l
o
r
_
a
d
d
:
 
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
a
d
d
:
:
C
o
l
o
r
A
d
d
T
a
b
l
e
,
 
 
 
 
p
u
b
 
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
R
u
l
e
s
,
 
 
 
 
/
/
/
 
G
l
o
b
a
l
 
g
a
m
e
p
l
a
y
 
c
o
n
s
t
a
n
t
s
 
(
v
i
s
i
o
n
,
 
g
a
p
 
g
e
n
e
r
a
t
o
r
,
 
e
t
c
.
)
.
 
 
 
 
p
u
b
 
g
e
n
e
r
a
l
:
 
G
e
n
e
r
a
l
R
u
l
e
s
,
 
 
 
 
/
/
/
 
`
[
G
e
n
e
r
a
l
]
 
R
e
v
e
a
l
T
r
i
g
g
e
r
R
a
d
i
u
s
`
,
 
R
u
l
e
s
+
6
2
C
:
 
c
t
o
r
6
6
5
E
D
E
 
s
t
o
r
e
s
5
;
 
 
 
 
/
/
/
 
R
e
a
d
G
e
n
e
r
a
l
6
7
1
8
1
C
.
.
6
7
1
8
3
6
 
u
s
e
s
 
R
e
a
d
I
n
t
5
2
7
6
D
0
 
o
v
e
r
 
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
 
f
i
e
l
d
,
 
 
 
 
/
/
/
 
w
i
t
h
o
u
t
 
c
l
a
m
p
i
n
g
.
 
O
r
d
e
r
e
d
 
r
u
l
e
 
p
a
s
s
e
s
 
u
s
e
 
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
y
p
e
d
 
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
 
 
 
 
/
/
/
 
E
x
e
c
u
t
e
d
 
r
e
a
d
e
r
 
c
o
n
t
r
o
l
s
:
 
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
t
r
i
g
g
e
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
a
l
u
e
s
.
 
 
 
 
r
e
v
e
a
l
_
t
r
i
g
g
e
r
_
r
a
d
i
u
s
:
 
i
3
2
,
 
 
 
 
/
/
/
 
S
i
g
n
e
d
 
`
[
A
I
]
 
A
I
B
a
s
e
S
p
a
c
i
n
g
`
;
 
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
 
d
e
f
a
u
l
t
 
i
s
 
1
.
 
I
t
s
 
m
a
g
n
i
t
u
d
e
 
 
 
 
/
/
/
 
i
s
 
a
t
 
m
o
s
t
 
[
`
A
I
_
B
A
S
E
_
S
P
A
C
I
N
G
_
L
I
M
I
T
`
]
.
 
 
 
 
p
u
b
 
a
i
_
b
a
s
e
_
s
p
a
c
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
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
`
[
G
e
n
e
r
a
l
]
 
S
h
i
p
y
a
r
d
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
.
 
 
 
 
p
u
b
 
s
h
i
p
y
a
r
d
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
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
 
`
[
G
e
n
e
r
a
l
]
 
R
e
p
a
i
r
B
a
y
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
 
(
R
u
l
e
s
+
8
5
0
)
.
 
 
 
 
p
u
b
 
r
e
p
a
i
r
_
b
a
y
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
r
e
s
o
l
v
e
d
 
`
[
A
I
]
 
B
u
i
l
d
C
o
n
s
t
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
.
 
 
 
 
b
u
i
l
d
_
c
o
n
s
t
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
r
e
s
o
l
v
e
d
 
`
[
A
I
]
 
B
u
i
l
d
P
o
w
e
r
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
.
 
 
 
 
p
u
b
 
b
u
i
l
d
_
p
o
w
e
r
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
r
e
s
o
l
v
e
d
 
`
[
A
I
]
 
B
u
i
l
d
R
e
f
i
n
e
r
y
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
.
 
 
 
 
p
u
b
 
b
u
i
l
d
_
r
e
f
i
n
e
r
y
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
r
e
s
o
l
v
e
d
 
`
[
A
I
]
 
B
u
i
l
d
B
a
r
r
a
c
k
s
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
.
 
 
 
 
p
u
b
 
b
u
i
l
d
_
b
a
r
r
a
c
k
s
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
`
[
A
I
]
 
B
u
i
l
d
T
e
c
h
=
`
 
i
d
e
n
t
i
t
i
e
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
 
n
a
t
i
v
e
 
 
 
 
/
/
/
 
F
i
r
s
t
B
u
i
l
d
a
b
l
e
F
r
o
m
A
r
r
a
y
 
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
-
d
i
s
a
b
l
e
d
 
t
a
i
l
.
 
 
 
 
p
u
b
 
b
u
i
l
d
_
t
e
c
h
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
r
e
s
o
l
v
e
d
 
`
[
A
I
]
 
B
u
i
l
d
W
e
a
p
o
n
s
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
.
 
 
 
 
p
u
b
 
b
u
i
l
d
_
w
e
a
p
o
n
s
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
r
e
s
o
l
v
e
d
 
`
[
A
I
]
 
B
u
i
l
d
R
a
d
a
r
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
.
 
 
 
 
p
u
b
 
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
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
r
e
s
o
l
v
e
d
 
`
[
A
I
]
 
A
l
l
i
e
d
B
a
s
e
D
e
f
e
n
s
e
s
=
`
,
 
 
 
 
/
/
/
 
`
S
o
v
i
e
t
B
a
s
e
D
e
f
e
n
s
e
s
=
`
 
a
n
d
 
`
T
h
i
r
d
B
a
s
e
D
e
f
e
n
s
e
s
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
 
 
 
 
/
/
/
 
(
`
R
u
l
e
s
+
0
x
9
5
4
`
,
 
`
+
0
x
9
7
0
`
,
 
`
+
0
x
9
8
C
`
,
 
r
e
a
d
 
l
i
k
e
 
t
h
e
 
o
t
h
e
r
 
B
a
s
e
P
l
a
n
 
l
i
s
t
s
 
 
 
 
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
6
7
3
0
5
8
.
.
0
x
0
0
6
7
3
2
D
0
`
)
:
 
t
h
e
 
c
o
m
p
u
t
e
r
'
s
 
b
a
s
e
 
d
e
f
e
n
s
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
 
b
y
 
 
 
 
/
/
/
 
s
i
d
e
 
(
[
`
S
e
l
f
:
:
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
`
]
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
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
p
u
b
 
s
o
v
i
e
t
_
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
p
u
b
 
t
h
i
r
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
r
e
s
o
l
v
e
d
 
`
[
A
I
]
 
C
o
n
c
r
e
t
e
W
a
l
l
s
=
`
 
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
 
i
d
e
n
t
i
t
i
e
s
 
 
 
 
/
/
/
 
(
t
h
e
 
T
y
p
e
L
i
s
t
 
a
t
 
`
R
u
l
e
s
+
0
x
A
5
0
`
,
 
i
t
e
m
s
 
`
+
0
x
A
5
4
`
,
 
c
o
u
n
t
 
`
+
0
x
A
6
0
`
,
 
r
e
a
d
 
 
 
 
/
/
/
 
l
i
k
e
 
t
h
e
 
l
i
s
t
s
 
a
b
o
v
e
 
a
t
 
`
0
x
0
0
6
7
3
7
5
B
.
.
0
x
0
0
6
7
3
8
2
4
`
;
 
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
 
 
 
 
/
/
/
 
l
e
a
v
e
s
 
i
t
 
e
m
p
t
y
,
 
`
0
x
0
0
6
6
6
4
1
B
.
.
0
x
0
0
6
6
6
4
3
0
`
)
:
 
t
h
e
 
c
o
m
p
u
t
e
r
'
s
 
w
a
l
l
 
t
y
p
e
s
 
 
 
 
/
/
/
 
(
`
s
i
m
:
:
a
i
_
b
a
s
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
`
)
.
 
 
 
 
p
u
b
 
c
o
n
c
r
e
t
e
_
w
a
l
l
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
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
 
R
u
l
e
s
C
l
a
s
s
:
:
R
e
a
d
A
I
6
7
2
A
E
0
,
 
N
S
G
a
t
e
s
6
7
3
8
3
0
.
.
6
7
3
8
7
0
 
a
n
d
 
 
 
 
/
/
/
 
E
W
G
a
t
e
s
6
7
3
8
7
5
.
.
6
7
3
8
A
7
:
 
o
r
d
e
r
e
d
 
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
 
l
i
s
t
s
.
 
C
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
 
 
 
 
/
/
/
6
6
6
4
3
7
.
.
6
6
6
4
6
8
 
l
e
a
v
e
s
 
b
o
t
h
 
e
m
p
t
y
;
 
o
m
i
t
t
e
d
/
e
m
p
t
y
 
r
e
a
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
m
.
 
 
 
 
p
u
b
 
n
s
_
g
a
t
e
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
p
u
b
 
e
w
_
g
a
t
e
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
o
u
r
c
e
-
o
r
d
e
r
e
d
 
r
e
s
o
l
v
e
d
 
`
[
G
e
n
e
r
a
l
]
 
H
a
r
v
e
s
t
e
r
U
n
i
t
=
`
 
U
n
i
t
T
y
p
e
 
i
d
e
n
t
i
t
i
e
s
.
 
 
 
 
p
u
b
 
h
a
r
v
e
s
t
e
r
_
u
n
i
t
_
t
y
p
e
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
S
i
g
n
e
d
 
H
a
r
d
/
N
o
r
m
a
l
/
E
a
s
y
 
v
e
c
t
o
r
s
 
c
o
n
s
u
m
e
d
 
d
i
r
e
c
t
l
y
 
b
y
 
B
a
s
e
P
l
a
n
 
R
e
c
a
l
c
.
 
 
 
 
p
u
b
 
a
i
_
s
l
a
v
e
_
m
i
n
e
r
_
n
u
m
b
e
r
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
p
u
b
 
a
i
_
e
x
t
r
a
_
r
e
f
i
n
e
r
i
e
s
:
 
V
e
c
<
i
3
2
>
,
 
 
 
 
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
b
a
s
e
_
d
e
f
e
n
s
e
_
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
i
3
2
>
,
 
 
 
 
p
u
b
 
s
o
v
i
e
t
_
b
a
s
e
_
d
e
f
e
n
s
e
_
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
i
3
2
>
,
 
 
 
 
p
u
b
 
t
h
i
r
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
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
i
3
2
>
,
 
 
 
 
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
-
R
A
2
 
`
[
A
I
]
 
T
i
b
e
r
i
u
m
N
e
a
r
S
c
a
n
=
`
 
(
c
e
l
l
 
r
a
d
i
u
s
 
t
o
 
s
c
a
n
 
f
o
r
 
o
r
e
 
i
n
 
a
 
 
 
 
/
/
/
 
s
i
n
g
l
e
 
p
a
t
c
h
,
 
g
a
m
e
.
e
x
e
 
R
u
l
e
s
C
l
a
s
s
+
0
x
1
3
E
0
)
.
 
A
b
s
e
n
t
 
i
n
 
Y
R
;
 
d
e
f
a
u
l
t
 
0
 
 
 
 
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
.
 
C
o
n
s
u
m
e
d
 
w
h
e
n
 
t
h
e
 
R
A
2
 
p
r
o
f
i
l
e
 
i
s
 
a
c
t
i
v
e
.
 
 
 
 
p
u
b
 
t
i
b
e
r
i
u
m
_
n
e
a
r
_
s
c
a
n
:
 
i
3
2
,
 
 
 
 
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
-
R
A
2
 
`
[
A
I
]
 
T
i
b
e
r
i
u
m
F
a
r
S
c
a
n
=
`
 
(
c
e
l
l
 
r
a
d
i
u
s
 
t
o
 
f
i
n
d
 
a
 
n
e
w
 
o
r
e
 
 
 
 
/
/
/
 
p
a
t
c
h
,
 
g
a
m
e
.
e
x
e
 
R
u
l
e
s
C
l
a
s
s
+
0
x
1
3
E
4
)
.
 
A
b
s
e
n
t
 
i
n
 
Y
R
;
 
d
e
f
a
u
l
t
 
0
.
 
 
 
 
p
u
b
 
t
i
b
e
r
i
u
m
_
f
a
r
_
s
c
a
n
:
 
i
3
2
,
 
 
 
 
/
/
/
 
S
i
g
n
e
d
 
`
[
G
e
n
e
r
a
l
]
 
A
I
N
a
v
a
l
Y
a
r
d
A
d
j
a
c
e
n
c
y
=
`
 
i
n
 
c
e
l
l
s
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
s
t
r
u
c
t
o
r
 
 
 
 
/
/
/
 
d
e
f
a
u
l
t
 
i
s
 
2
0
 
a
n
d
 
t
h
e
 
c
o
n
s
u
m
e
r
 
s
h
i
f
t
s
 
i
t
 
l
e
f
t
 
b
y
 
e
i
g
h
t
 
w
i
t
h
o
u
t
 
c
l
a
m
p
i
n
g
.
 
 
 
 
p
u
b
 
a
i
_
n
a
v
a
l
_
y
a
r
d
_
a
d
j
a
c
e
n
c
y
:
 
i
3
2
,
 
 
 
 
/
/
/
 
R
e
s
e
t
 
v
a
l
u
e
 
o
f
 
`
[
S
p
e
c
i
a
l
F
l
a
g
s
]
 
I
n
i
t
i
a
l
V
e
t
e
r
a
n
=
`
.
 
T
h
e
 
s
i
m
i
l
a
r
l
y
 
n
a
m
e
d
 
 
 
 
/
/
/
 
s
t
o
c
k
 
`
[
G
e
n
e
r
a
l
]
`
 
k
e
y
 
i
s
 
n
o
t
 
r
e
a
d
 
b
y
 
t
h
e
 
n
a
t
i
v
e
 
S
p
e
c
i
a
l
F
l
a
g
s
 
p
a
r
s
e
r
.
 
 
 
 
p
u
b
 
i
n
i
t
i
a
l
_
v
e
t
e
r
a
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
 
I
n
f
a
n
t
r
y
 
I
D
s
 
i
n
 
r
e
g
i
s
t
r
y
 
o
r
d
e
r
.
 
 
 
 
p
u
b
 
i
n
f
a
n
t
r
y
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
V
e
h
i
c
l
e
 
I
D
s
 
i
n
 
r
e
g
i
s
t
r
y
 
o
r
d
e
r
.
 
 
 
 
p
u
b
 
v
e
h
i
c
l
e
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
A
i
r
c
r
a
f
t
 
I
D
s
 
i
n
 
r
e
g
i
s
t
r
y
 
o
r
d
e
r
.
 
 
 
 
p
u
b
 
a
i
r
c
r
a
f
t
_
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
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
 
I
D
s
 
i
n
 
r
e
g
i
s
t
r
y
 
o
r
d
e
r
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
i
d
s
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
/
/
/
 
T
h
e
 
`
[
G
e
n
e
r
a
l
]
 
P
r
e
r
e
q
u
i
s
i
t
e
*
`
 
l
i
s
t
s
 
(
R
u
l
e
s
 
`
+
0
x
3
5
8
.
.
+
0
x
3
E
4
`
)
,
 
i
n
 
 
 
 
/
/
/
 
[
`
P
r
e
r
e
q
u
i
s
i
t
e
G
r
o
u
p
:
:
A
L
L
`
]
 
o
r
d
e
r
:
 
a
n
 
o
n
-
m
a
p
 
b
u
i
l
d
i
n
g
 
o
f
 
a
n
y
 
o
f
 
t
h
e
m
 
 
 
 
/
/
/
 
m
e
e
t
s
 
t
h
a
t
 
g
r
o
u
p
 
i
n
 
C
a
n
B
u
i
l
d
.
 
 
 
 
p
r
e
r
e
q
u
i
s
i
t
e
_
l
i
s
t
s
:
 
[
V
e
c
<
P
r
e
r
e
q
u
i
s
i
t
e
>
;
 
6
]
,
 
 
 
 
/
/
/
 
I
m
m
u
t
a
b
l
e
 
g
a
m
e
p
l
a
y
 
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
f
 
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
 
R
u
l
e
s
 
r
e
g
i
s
t
r
y
 
c
a
t
a
l
o
g
.
 
 
 
 
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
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
G
e
n
e
r
i
c
P
r
e
r
e
q
u
i
s
i
t
e
s
>
,
 
 
 
 
/
/
/
 
I
m
m
u
t
a
b
l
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
f
 
N
a
t
i
v
e
R
u
l
e
s
R
e
g
i
s
t
r
y
S
t
a
t
e
'
s
 
o
r
d
e
r
e
d
 
a
r
m
o
r
 
c
a
t
a
l
o
g
.
 
 
 
 
a
r
e
s
_
a
r
m
o
r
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
r
u
l
e
s
:
:
a
r
e
s
_
a
r
m
o
r
:
:
A
r
m
o
r
C
a
t
a
l
o
g
>
,
 
 
 
 
e
m
p
_
s
p
a
r
k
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
S
t
r
i
n
g
>
,
 
 
 
 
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
r
e
s
 
p
l
a
y
s
 
i
n
 
t
h
i
s
 
g
a
m
e
,
 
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
 
f
r
o
m
 
i
t
s
 
R
u
l
e
s
 
l
a
y
e
r
s
 
 
 
 
/
/
/
 
a
n
d
 
`
a
r
e
s
.
m
i
x
`
 
b
y
 
`
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
`
.
 
R
e
a
d
 
t
h
r
o
u
g
h
 
[
`
S
e
l
f
:
:
a
r
e
s
`
]
.
 
 
 
 
a
r
e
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
 
V
E
R
A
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
'
s
 
A
r
e
s
 
s
e
t
t
i
n
g
 
O
f
f
 
i
s
 
w
h
a
t
 
k
e
e
p
s
 
A
r
e
s
 
f
r
o
m
 
p
l
a
y
i
n
g
 
i
n
 
 
 
 
/
/
/
 
t
h
i
s
 
g
a
m
e
.
 
R
e
a
d
 
t
h
r
o
u
g
h
 
[
`
S
e
l
f
:
:
a
r
e
s
_
k
e
p
t
_
o
f
f
`
]
.
 
 
 
 
a
r
e
s
_
k
e
p
t
_
o
f
f
:
 
b
o
o
l
,
 
 
 
 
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
 
P
h
o
b
o
s
 
p
l
a
y
s
 
i
n
 
t
h
i
s
 
g
a
m
e
,
 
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
 
f
r
o
m
 
i
t
s
 
R
u
l
e
s
 
 
 
 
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
 
b
y
 
`
r
u
l
e
s
:
:
p
h
o
b
o
s
_
s
w
i
t
c
h
`
.
 
R
e
a
d
 
t
h
r
o
u
g
h
 
[
`
S
e
l
f
:
:
p
h
o
b
o
s
`
]
.
 
 
 
 
p
h
o
b
o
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
 
V
E
R
A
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
i
s
 
g
a
m
e
 
p
l
a
y
s
 
R
A
2
 
M
o
d
e
 
(
d
o
c
s
/
r
a
2
-
m
o
d
e
.
m
d
)
,
 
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
 
 
 
 
/
/
/
 
a
t
 
l
o
a
d
 
f
r
o
m
 
t
h
e
 
l
a
u
n
c
h
'
s
 
c
h
o
i
c
e
 
(
`
u
t
i
l
:
:
r
a
2
_
l
a
u
n
c
h
`
)
.
 
R
e
a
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
 
[
`
S
e
l
f
:
:
r
a
2
`
]
.
 
 
 
 
r
a
2
:
 
b
o
o
l
,
 
 
 
 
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
 
i
t
s
 
R
u
l
e
s
 
w
e
r
e
 
r
e
a
d
 
t
h
e
 
A
r
e
s
 
w
a
y
 
(
`
a
r
e
s
_
s
w
i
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
w
a
y
`
)
.
 
 
 
 
/
/
/
 
R
e
a
d
 
t
h
r
o
u
g
h
 
[
`
S
e
l
f
:
:
r
e
a
d
s
_
a
r
e
s
_
w
a
y
`
]
.
 
 
 
 
r
e
a
d
s
_
a
r
e
s
_
w
a
y
:
 
b
o
o
l
,
    /// VERA's own switches, read from the `[VERA]` section of the rules.
    /// Read through [`Self::vera_features`].
    vera_features: crate::rules::vera_features::VeraFeatures,
 
 
 
 
a
r
e
s
_
g
l
o
b
a
l
_
c
o
n
t
r
o
l
s
:
 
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
n
a
t
i
v
e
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
:
:
A
r
e
s
G
l
o
b
a
l
C
o
n
t
r
o
l
s
,
 
 
 
 
/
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
f
 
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
 
A
r
e
s
 
`
[
M
o
u
s
e
C
u
r
s
o
r
s
]
`
 
l
i
s
t
.
 
 
 
 
a
r
e
s
_
m
o
u
s
e
_
c
u
r
s
o
r
s
:
 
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
a
r
e
s
_
m
o
u
s
e
_
c
u
r
s
o
r
:
:
M
o
u
s
e
C
u
r
s
o
r
s
,
 
 
 
 
/
/
/
 
E
a
c
h
 
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
'
s
 
A
r
e
s
 
`
C
u
r
s
o
r
`
/
`
N
o
C
u
r
s
o
r
`
,
 
b
y
 
u
p
p
e
r
c
a
s
e
 
I
D
.
 
 
 
 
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
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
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
a
r
e
s
_
m
o
u
s
e
_
c
u
r
s
o
r
:
:
S
u
p
e
r
W
e
a
p
o
n
C
u
r
s
o
r
s
>
,
 
 
 
 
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
 
t
y
p
e
-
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
 
i
n
d
e
x
 
f
o
r
 
t
h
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
 
h
o
o
k
s
;
 
r
e
b
u
i
l
t
 
t
o
g
e
t
h
e
r
 
 
 
 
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
 
R
u
l
e
S
e
t
 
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
 
l
o
a
d
/
r
e
s
e
t
/
p
a
s
s
.
 
T
h
e
 
c
a
t
a
l
o
g
 
a
b
o
v
e
 
i
s
 
i
t
s
 
 
 
 
/
/
/
 
o
n
l
y
 
s
o
u
r
c
e
 
o
f
 
t
r
u
t
h
.
 
T
h
i
s
 
c
a
c
h
e
 
i
s
 
n
o
t
 
s
e
r
i
a
l
i
z
e
d
 
o
r
 
h
a
s
h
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
.
 
 
 
 
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
_
a
l
t
e
r
n
a
t
e
s
:
 
H
a
s
h
S
e
t
<
T
y
p
e
H
a
n
d
l
e
>
,
 
 
 
 
/
/
/
 
A
l
l
 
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
 
S
W
 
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
 
o
f
 
s
u
p
p
o
r
t
e
d
 
e
f
f
e
c
t
 
T
y
p
e
s
.
 
 
 
 
/
/
/
 
I
m
m
u
t
a
b
l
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
f
 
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
 
P
r
o
c
e
s
s
e
d
R
u
l
e
s
 
r
e
g
i
s
t
r
y
;
 
t
h
e
 
t
y
p
e
d
 
 
 
 
/
/
/
 
a
u
x
/
l
i
s
t
 
f
i
e
l
d
s
 
r
e
m
a
i
n
 
r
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
m
p
a
t
i
b
i
l
i
t
y
 
v
i
e
w
s
 
f
r
o
m
 
t
h
a
t
 
s
o
u
r
c
e
.
 
 
 
 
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
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
:
 
 
 
 
 
 
 
 
B
T
r
e
e
M
a
p
<
S
t
r
i
n
g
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
t
y
p
e
:
:
A
r
e
s
S
u
p
e
r
W
e
a
p
o
n
M
e
t
a
d
a
t
a
>
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
S
W
.
T
e
c
h
L
e
v
e
l
`
/
`
S
W
.
A
u
x
T
e
c
h
n
o
s
`
/
`
S
W
.
N
e
g
T
e
c
h
n
o
s
`
 
f
o
r
 
e
v
e
r
y
 
 
 
 
/
/
/
 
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
,
 
p
r
o
j
e
c
t
e
d
 
f
r
o
m
 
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
 
r
e
g
i
s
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
 
 
 
 
p
h
o
b
o
s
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
m
e
t
a
d
a
t
a
:
 
 
 
 
 
 
 
 
B
T
r
e
e
M
a
p
<
S
t
r
i
n
g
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
t
y
p
e
:
:
P
h
o
b
o
s
S
u
p
e
r
W
e
a
p
o
n
A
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
>
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
G
l
o
b
a
l
C
o
n
t
r
o
l
s
]
 
A
l
l
o
w
P
a
r
a
l
l
e
l
A
I
Q
u
e
u
e
s
=
`
 
a
n
d
 
t
h
e
 
 
 
 
/
/
/
 
`
F
o
r
b
i
d
P
a
r
a
l
l
e
l
A
I
Q
u
e
u
e
s
.
*
`
 
c
a
t
e
g
o
r
y
 
s
w
i
t
c
h
e
s
.
 
 
 
 
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
:
 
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
p
h
o
b
o
s
_
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
:
:
P
a
r
a
l
l
e
l
A
i
Q
u
e
u
e
R
u
l
e
s
,
 
 
 
 
/
/
/
 
R
u
l
e
s
-
d
r
i
v
e
n
 
t
e
r
r
a
i
n
 
l
a
n
d
-
t
y
p
e
 
s
e
m
a
n
t
i
c
s
 
k
e
y
e
d
 
b
y
 
T
M
P
 
l
a
n
d
 
b
y
t
e
.
 
 
 
 
p
u
b
 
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
 
T
e
r
r
a
i
n
R
u
l
e
s
,
 
 
 
 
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
[
T
i
b
e
r
i
u
m
s
]
`
 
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
 
i
n
 
G
a
m
e
M
D
 
t
y
p
e
 
o
r
d
e
r
.
 
 
 
 
p
u
b
 
t
i
b
e
r
i
u
m
_
t
y
p
e
s
:
 
T
i
b
e
r
i
u
m
T
y
p
e
R
e
g
i
s
t
r
y
,
 
 
 
 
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
 
o
b
j
e
c
t
 
t
y
p
e
 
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
 
(
T
I
B
T
R
E
*
,
 
T
R
E
E
*
,
 
R
O
C
K
*
,
 
e
t
c
.
)
 
k
e
y
e
d
 
b
y
 
 
 
 
/
/
/
 
u
p
p
e
r
c
a
s
e
 
s
e
c
t
i
o
n
 
n
a
m
e
.
 
D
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
 
`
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
`
 
(
l
a
n
d
 
s
e
m
a
n
t
i
c
s
)
;
 
 
 
 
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
e
 
p
e
r
-
d
e
c
o
r
a
t
i
o
n
-
o
b
j
e
c
t
 
t
y
p
e
s
 
p
a
r
s
e
d
 
f
r
o
m
 
`
[
T
e
r
r
a
i
n
T
y
p
e
s
]
`
.
 
 
 
 
p
u
b
 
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
t
y
p
e
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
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
T
y
p
e
>
,
 
 
 
 
/
/
/
 
I
m
m
u
t
a
b
l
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
f
 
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
-
r
e
s
i
d
e
n
t
 
O
v
e
r
l
a
y
 
t
y
p
e
 
r
e
a
d
e
r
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
o
v
e
r
l
a
y
_
t
y
p
e
s
:
:
O
v
e
r
l
a
y
T
y
p
e
R
e
g
i
s
t
r
y
>
,
 
 
 
 
/
/
/
 
R
u
l
e
s
-
d
r
i
v
e
n
 
b
r
i
d
g
e
 
d
e
s
t
r
u
c
t
i
o
n
 
d
e
f
a
u
l
t
s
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
r
u
l
e
s
:
 
B
r
i
d
g
e
R
u
l
e
s
,
 
 
 
 
/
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
-
s
t
a
r
t
 
c
r
a
t
e
 
c
o
u
n
t
s
 
a
n
d
 
c
r
a
t
e
 
o
v
e
r
l
a
y
 
i
m
a
g
e
s
 
f
r
o
m
 
`
[
C
r
a
t
e
R
u
l
e
s
]
`
.
 
 
 
 
p
u
b
 
c
r
a
t
e
_
r
u
l
e
s
:
 
C
r
a
t
e
R
u
l
e
s
,
 
 
 
 
/
/
/
 
T
h
e
 
f
i
x
e
d
 
n
i
n
e
t
e
e
n
-
e
n
t
r
y
 
`
[
P
o
w
e
r
u
p
s
]
`
 
c
r
a
t
e
 
o
u
t
c
o
m
e
 
t
a
b
l
e
.
 
N
a
t
i
v
e
 
k
e
e
p
s
 
 
 
 
/
/
/
 
i
t
 
i
n
 
f
o
u
r
 
g
l
o
b
a
l
s
 
o
u
t
s
i
d
e
 
`
R
u
l
e
s
C
l
a
s
s
`
;
 
t
h
e
 
s
l
o
t
 
o
r
d
e
r
 
i
s
 
w
h
a
t
 
m
a
t
t
e
r
s
.
 
 
 
 
p
u
b
 
p
o
w
e
r
u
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
r
u
l
e
s
:
:
p
o
w
e
r
u
p
s
:
:
P
o
w
e
r
u
p
T
a
b
l
e
,
 
 
 
 
/
/
/
 
G
a
r
r
i
s
o
n
/
b
u
n
k
e
r
/
o
p
e
n
-
t
o
p
p
e
d
 
c
o
m
b
a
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
 
f
r
o
m
 
[
C
o
m
b
a
t
D
a
m
a
g
e
]
.
 
 
 
 
p
u
b
 
g
a
r
r
i
s
o
n
_
r
u
l
e
s
:
 
G
a
r
r
i
s
o
n
R
u
l
e
s
,
 
 
 
 
/
/
/
 
`
[
W
a
l
l
M
o
d
e
l
]
 
A
l
l
i
e
d
W
a
l
l
T
r
a
n
s
p
a
r
e
n
c
y
`
 
—
 
`
R
u
l
e
s
C
l
a
s
s
+
0
x
1
8
5
0
`
,
 
r
e
a
d
 
b
y
 
 
 
 
/
/
/
 
`
R
u
l
e
s
C
l
a
s
s
:
:
R
e
a
d
W
a
l
l
M
o
d
e
l
`
 
(
b
o
d
y
 
0
x
0
0
6
6
D
1
F
0
-
0
x
0
0
6
6
D
2
6
2
)
 
a
t
 
 
 
 
/
/
/
 
0
x
0
0
6
6
D
2
0
E
/
0
x
0
0
6
6
D
2
2
E
 
w
i
t
h
 
k
e
y
 
s
t
r
i
n
g
 
0
x
0
0
8
3
B
3
9
C
,
 
d
e
f
a
u
l
t
 
`
f
a
l
s
e
`
 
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
t
o
r
e
 
a
t
 
0
x
0
0
6
6
7
8
2
5
.
 
I
t
s
 
o
n
e
 
c
o
n
s
u
m
e
r
 
i
s
 
t
h
e
 
 
 
 
/
/
/
 
l
i
n
e
-
o
f
-
f
i
r
e
 
w
a
l
k
'
s
 
w
a
l
l
 
a
r
m
 
(
0
x
0
0
4
C
C
4
5
8
)
:
 
w
h
e
n
 
s
e
t
,
 
a
 
w
a
l
l
 
b
e
l
o
n
g
i
n
g
 
 
 
 
/
/
/
 
t
o
 
a
 
h
o
u
s
e
 
a
l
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
i
r
e
r
 
s
t
o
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
 
t
h
e
 
s
h
o
t
.
 
S
t
o
c
k
 
r
u
l
e
s
 
 
 
 
/
/
/
 
s
e
t
 
i
t
 
t
o
 
`
n
o
`
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
`
[
W
a
l
l
M
o
d
e
l
]
 
W
a
l
l
P
e
n
e
t
r
a
t
o
r
T
h
r
e
s
h
o
l
d
`
 
—
 
a
 
D
O
U
B
L
E
 
a
t
 
`
+
0
x
1
8
5
8
`
,
 
r
e
a
d
 
a
t
 
 
 
 
/
/
/
 
0
x
0
0
6
6
D
2
4
A
 
w
i
t
h
 
k
e
y
 
s
t
r
i
n
g
 
0
x
0
0
8
3
B
3
8
4
 
a
n
d
 
s
t
o
r
e
d
 
b
y
 
t
h
e
 
`
F
S
T
P
`
 
a
t
 
 
 
 
/
/
/
 
0
x
0
0
6
6
D
2
4
F
 
—
 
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
 
N
O
T
 
p
a
r
s
e
d
 
h
e
r
e
:
 
i
t
 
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
 
A
I
'
s
 
 
 
 
/
/
/
 
"
f
i
r
e
 
t
h
r
o
u
g
h
 
w
a
l
l
s
 
a
n
y
w
a
y
"
 
d
e
c
i
s
i
o
n
,
 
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
 
m
e
c
h
a
n
i
s
m
 
w
i
t
h
 
n
o
 
 
 
 
/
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
 
i
n
 
t
h
i
s
 
t
r
e
e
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
a
l
l
_
t
r
a
n
s
p
a
r
e
n
c
y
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
[
E
l
e
v
a
t
i
o
n
M
o
d
e
l
]
`
,
 
I
n
R
a
n
g
e
'
s
 
r
a
n
g
e
 
b
o
n
u
s
 
f
o
r
 
a
 
s
h
o
t
 
f
i
r
e
d
 
d
o
w
n
h
i
l
l
.
 
 
 
 
p
u
b
 
e
l
e
v
a
t
i
o
n
_
m
o
d
e
l
:
 
E
l
e
v
a
t
i
o
n
M
o
d
e
l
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
d
i
a
t
i
o
n
-
f
i
e
l
d
 
c
o
n
s
t
a
n
t
s
 
f
r
o
m
 
[
R
a
d
i
a
t
i
o
n
]
.
 
`
s
i
t
e
_
w
a
r
h
e
a
d
`
 
i
s
 
 
 
 
/
/
/
 
r
e
s
o
l
v
e
d
 
o
n
c
e
 
w
h
e
n
 
t
h
e
 
s
e
t
 
i
s
 
b
u
i
l
t
:
 
a
 
w
r
i
t
e
 
t
o
 
i
t
 
a
f
t
e
r
w
a
r
d
s
 
i
s
 
n
o
t
 
 
 
 
/
/
/
 
s
e
e
n
 
b
y
 
[
`
S
e
l
f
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
s
i
t
e
_
w
a
r
h
e
a
d
`
]
.
 
 
 
 
p
u
b
 
r
a
d
i
a
t
i
o
n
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
R
u
l
e
s
,
 
 
 
 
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
:
 
t
h
e
 
w
a
r
h
e
a
d
 
`
r
a
d
i
a
t
i
o
n
.
s
i
t
e
_
w
a
r
h
e
a
d
`
 
n
a
m
e
s
,
 
a
s
 
 
 
 
/
/
/
 
[
`
S
e
l
f
:
:
r
e
s
o
l
v
e
_
h
a
n
d
l
e
s
`
]
 
r
e
s
o
l
v
e
d
 
i
t
 
(
[
`
S
e
l
f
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
s
i
t
e
_
w
a
r
h
e
a
d
`
]
)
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
s
i
t
e
_
w
a
r
h
e
a
d
:
 
O
p
t
i
o
n
<
W
a
r
h
e
a
d
H
a
n
d
l
e
>
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
S
h
i
e
l
d
T
y
p
e
s
]
`
 
c
a
t
a
l
o
g
,
 
r
e
a
d
 
p
e
r
 
R
u
l
e
s
 
p
a
s
s
 
b
y
 
t
h
e
 
o
r
d
e
r
e
d
 
 
 
 
/
/
/
 
P
r
o
c
e
s
s
 
o
w
n
e
r
.
 
E
m
p
t
y
 
i
n
 
b
u
i
l
d
s
 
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
 
c
a
p
a
b
i
l
i
t
y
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
h
o
b
o
s
"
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
h
i
e
l
d
_
t
y
p
e
s
:
 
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
p
h
o
b
o
s
_
s
h
i
e
l
d
s
:
:
S
h
i
e
l
d
T
y
p
e
C
a
t
a
l
o
g
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
I
n
s
i
g
n
i
a
T
y
p
e
s
]
`
 
c
a
t
a
l
o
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
p
h
o
b
o
s
"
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
 
i
n
s
i
g
n
i
a
_
t
y
p
e
s
:
 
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
s
i
g
n
i
a
_
t
y
p
e
:
:
I
n
s
i
g
n
i
a
T
y
p
e
C
a
t
a
l
o
g
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
G
e
n
e
r
a
l
]
`
/
`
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
`
 
i
n
s
i
g
n
i
a
 
s
e
t
t
i
n
g
s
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
h
o
b
o
s
"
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
 
p
h
o
b
o
s
_
d
r
a
w
_
g
l
o
b
a
l
s
:
 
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
s
i
g
n
i
a
_
t
y
p
e
:
:
P
h
o
b
o
s
D
r
a
w
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
s
h
i
e
l
d
 
g
l
o
b
a
l
s
:
 
`
[
C
o
m
b
a
t
D
a
m
a
g
e
]
 
S
h
i
e
l
d
A
p
p
l
y
A
r
m
o
r
M
u
l
t
`
 
a
n
d
 
 
 
 
/
/
/
 
`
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
 
S
h
i
e
l
d
.
C
o
n
d
i
t
i
o
n
Y
e
l
l
o
w
/
C
o
n
d
i
t
i
o
n
R
e
d
`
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
h
o
b
o
s
"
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
h
i
e
l
d
_
g
l
o
b
a
l
s
:
 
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
p
h
o
b
o
s
_
s
h
i
e
l
d
s
:
:
S
h
i
e
l
d
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
c
r
i
t
 
d
e
f
a
u
l
t
s
:
 
`
[
C
o
m
b
a
t
D
a
m
a
g
e
]
 
C
r
i
t
.
*
`
 
a
n
d
 
`
[
G
e
n
e
r
a
l
]
 
 
 
 
/
/
/
 
V
e
t
e
r
a
n
C
r
i
t
C
h
a
n
c
e
`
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
h
o
b
o
s
"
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
 
c
r
i
t
_
g
l
o
b
a
l
s
:
 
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
p
h
o
b
o
s
_
c
r
i
t
:
:
C
r
i
t
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
I
r
o
n
 
C
u
r
t
a
i
n
 
/
 
F
o
r
c
e
 
S
h
i
e
l
d
 
o
r
g
a
n
i
c
s
,
 
t
i
n
t
 
a
n
d
 
d
e
p
l
o
y
 
s
e
t
t
i
n
g
s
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
h
o
b
o
s
"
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
 
i
n
v
u
l
n
e
r
a
b
i
l
i
t
y
_
g
l
o
b
a
l
s
:
 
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
v
u
l
n
e
r
a
b
i
l
i
t
y
_
r
u
l
e
s
:
:
I
n
v
u
l
n
e
r
a
b
i
l
i
t
y
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
G
e
n
e
r
a
l
]
`
 
w
a
r
h
e
a
d
 
a
n
i
m
a
t
i
o
n
 
d
e
f
a
u
l
t
s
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
h
o
b
o
s
"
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
 
p
h
o
b
o
s
_
w
a
r
h
e
a
d
_
a
n
i
m
:
 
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
p
h
o
b
o
s
_
w
a
r
h
e
a
d
_
a
n
i
m
:
:
P
h
o
b
o
s
W
a
r
h
e
a
d
A
n
i
m
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
D
i
g
i
t
a
l
D
i
s
p
l
a
y
T
y
p
e
s
]
`
 
c
a
t
a
l
o
g
,
 
r
e
a
d
 
p
e
r
 
R
u
l
e
s
 
p
a
s
s
 
b
y
 
t
h
e
 
 
 
 
/
/
/
 
o
r
d
e
r
e
d
 
P
r
o
c
e
s
s
 
o
w
n
e
r
.
 
E
m
p
t
y
 
i
n
 
b
u
i
l
d
s
 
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
 
c
a
p
a
b
i
l
i
t
y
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
h
o
b
o
s
"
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
 
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
t
y
p
e
s
:
 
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
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
:
:
D
i
g
i
t
a
l
D
i
s
p
l
a
y
T
y
p
e
C
a
t
a
l
o
g
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
D
i
g
i
t
a
l
D
i
s
p
l
a
y
 
g
l
o
b
a
l
s
:
 
t
h
e
 
f
o
u
r
 
`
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
`
 
c
a
t
e
g
o
r
y
 
 
 
 
/
/
/
 
d
e
f
a
u
l
t
 
l
i
s
t
s
 
a
n
d
 
`
D
i
g
i
t
a
l
D
i
s
p
l
a
y
.
H
e
a
l
t
h
.
F
a
k
e
A
t
D
i
s
g
u
i
s
e
`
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
h
o
b
o
s
"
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
 
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
_
g
l
o
b
a
l
s
:
 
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
d
i
g
i
t
a
l
_
d
i
s
p
l
a
y
:
:
D
i
g
i
t
a
l
D
i
s
p
l
a
y
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
`
[
A
t
t
a
c
h
E
f
f
e
c
t
T
y
p
e
s
]
`
 
c
a
t
a
l
o
g
,
 
r
e
t
a
i
n
e
d
 
a
c
r
o
s
s
 
R
u
l
e
s
 
p
a
s
s
e
s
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
h
o
b
o
s
"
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
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
t
y
p
e
s
:
 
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
a
t
t
a
c
h
_
e
f
f
e
c
t
:
:
A
t
t
a
c
h
E
f
f
e
c
t
T
y
p
e
C
a
t
a
l
o
g
,
 
 
 
 
/
/
/
 
P
h
o
b
o
s
 
A
t
t
a
c
h
E
f
f
e
c
t
 
g
l
o
b
a
l
s
 
(
`
[
G
e
n
e
r
a
l
]
`
)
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
h
o
b
o
s
"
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
 
a
t
t
a
c
h
_
e
f
f
e
c
t
_
g
l
o
b
a
l
s
:
 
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
a
t
t
a
c
h
_
e
f
f
e
c
t
:
:
A
t
t
a
c
h
E
f
f
e
c
t
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
P
h
o
b
o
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
 
p
r
e
v
i
e
w
 
g
l
o
b
a
l
s
 
(
`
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
 
P
l
a
c
e
m
e
n
t
P
r
e
v
i
e
w
*
`
)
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
h
o
b
o
s
"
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
g
l
o
b
a
l
s
:
 
 
 
 
 
 
 
 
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
p
h
o
b
o
s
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
:
:
P
l
a
c
e
m
e
n
t
P
r
e
v
i
e
w
G
l
o
b
a
l
s
,
 
 
 
 
/
/
/
 
T
h
e
 
p
l
a
y
e
r
-
c
o
l
o
u
r
 
c
o
n
v
e
r
s
i
o
n
 
e
v
e
r
y
 
l
a
u
n
c
h
e
r
 
a
n
d
 
l
o
a
d
i
n
g
-
s
c
r
e
e
n
 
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
/
 
r
e
a
d
s
,
 
a
n
d
 
t
h
e
 
c
o
l
o
u
r
s
 
a
 
l
o
b
b
y
 
l
i
s
t
s
:
 
`
[
S
k
i
r
m
i
s
h
C
o
l
o
r
s
]
`
 
a
n
d
 
P
h
o
b
o
s
 
 
 
 
/
/
/
 
`
[
G
e
n
e
r
a
l
]
 
S
k
i
r
m
i
s
h
U
n
l
i
m
i
t
e
d
C
o
l
o
r
s
=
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
 
s
k
i
r
m
i
s
h
_
c
o
l
o
r
_
m
o
d
e
:
 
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
s
k
i
r
m
i
s
h
_
c
o
l
o
r
s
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
C
o
l
o
r
M
o
d
e
,
 
 
 
 
/
/
/
 
R
a
d
a
r
 
e
v
e
n
t
 
v
i
s
u
a
l
 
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
 
(
p
i
n
g
 
r
e
c
t
a
n
g
l
e
s
 
o
n
 
m
i
n
i
m
a
p
)
.
 
 
 
 
p
u
b
 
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
_
c
o
n
f
i
g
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
C
o
n
f
i
g
,
 
 
 
 
/
/
/
 
A
l
l
 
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
 
t
y
p
e
s
 
i
n
d
e
x
e
d
 
b
y
 
I
D
 
(
e
.
g
.
,
 
"
L
i
g
h
t
n
i
n
g
S
t
o
r
m
S
p
e
c
i
a
l
"
 
→
 
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
)
.
 
 
 
 
p
u
b
 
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
s
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
>
,
 
 
 
 
/
/
/
 
`
[
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
s
]
`
 
i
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
 
—
 
t
h
e
 
`
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
C
l
a
s
s
`
 
a
r
r
a
y
 
 
 
 
/
/
/
 
i
n
d
e
x
 
g
a
m
e
m
d
 
s
w
i
t
c
h
e
s
 
o
n
 
w
h
e
r
e
 
i
t
 
d
o
e
s
 
n
o
t
 
u
s
e
 
`
T
y
p
e
=
`
 
(
t
h
e
 
 
 
 
/
/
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
:
:
O
n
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
C
o
m
p
l
e
t
e
 
0
x
0
0
4
4
6
9
4
8
`
 
`
*
D
e
t
e
c
t
e
d
`
 
j
u
m
p
 
 
 
 
/
/
/
 
t
a
b
l
e
 
i
n
d
e
x
e
s
 
t
h
i
s
 
l
i
s
t
:
 
s
t
o
c
k
 
`
1
=
N
u
k
e
S
p
e
c
i
a
l
`
 
i
s
 
i
n
d
e
x
 
0
)
.
 
 
 
 
p
u
b
 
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
o
r
d
e
r
:
 
V
e
c
<
S
t
r
i
n
g
>
,
 
 
 
 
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
 
p
a
r
t
i
c
l
e
 
s
y
s
t
e
m
s
 
f
r
o
m
 
`
[
C
o
m
b
a
t
D
a
m
a
g
e
]
`
 
(
s
m
o
k
e
,
 
s
p
a
r
k
s
,
 
d
e
b
r
i
s
,
 
f
i
r
e
-
s
t
r
e
a
m
)
.
 
 
 
 
p
u
b
 
c
o
m
b
a
t
_
d
a
m
a
g
e
:
 
C
o
m
b
a
t
D
a
m
a
g
e
D
e
f
a
u
l
t
s
,
 
 
 
 
/
/
/
 
P
r
e
-
r
e
s
o
l
v
e
d
 
b
r
i
d
g
e
-
r
e
l
a
t
e
d
 
w
a
r
h
e
a
d
 
n
a
m
e
s
 
(
`
[
C
o
m
b
a
t
D
a
m
a
g
e
]
 
 
 
 
/
/
/
 
I
o
n
C
a
n
n
o
n
W
a
r
h
e
a
d
=
`
,
 
`
C
4
W
a
r
h
e
a
d
=
`
,
 
`
C
r
u
s
h
W
a
r
h
e
a
d
=
`
)
.
 
R
e
s
o
l
u
t
i
o
n
 
t
o
 
i
n
t
e
r
n
e
d
 
I
D
s
 
h
a
p
p
e
n
s
 
 
 
 
/
/
/
 
a
t
 
w
o
r
l
d
 
i
n
i
t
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
w
a
r
h
e
a
d
s
:
 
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
b
r
i
d
g
e
_
w
a
r
h
e
a
d
s
:
:
B
r
i
d
g
e
W
a
r
h
e
a
d
s
,
 
 
 
 
/
/
/
 
M
i
n
d
-
c
o
n
t
r
o
l
 
g
l
o
b
a
l
s
:
 
r
i
n
g
 
a
n
i
m
,
 
M
a
s
t
e
r
m
i
n
d
 
o
v
e
r
l
o
a
d
,
 
s
o
u
n
d
s
 
a
n
d
 
t
h
e
 
 
 
 
/
/
/
 
A
I
 
c
a
p
t
u
r
e
-
d
e
c
i
s
i
o
n
 
t
a
b
l
e
s
.
 
 
 
 
p
u
b
 
m
i
n
d
_
c
o
n
t
r
o
l
:
 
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
m
i
n
d
_
c
o
n
t
r
o
l
_
r
u
l
e
s
:
:
M
i
n
d
C
o
n
t
r
o
l
R
u
l
e
s
,
 
 
 
 
/
/
/
 
T
h
e
 
t
h
r
e
e
 
h
a
r
d
c
o
d
e
d
 
m
i
s
s
i
l
e
-
s
p
a
w
n
 
f
a
m
i
l
i
e
s
 
(
`
[
G
e
n
e
r
a
l
]
 
V
3
R
o
c
k
e
t
T
y
p
e
=
`
,
 
 
 
 
/
/
/
 
`
D
M
i
s
l
T
y
p
e
=
`
,
 
`
C
M
i
s
l
T
y
p
e
=
`
)
 
w
i
t
h
 
t
h
e
i
r
 
l
a
u
n
c
h
 
f
r
a
m
e
s
,
 
i
m
p
a
c
t
 
d
a
m
a
g
e
 
a
n
d
 
 
 
 
/
/
/
 
w
a
r
h
e
a
d
s
.
 
R
e
a
d
 
b
y
 
t
h
e
 
s
p
a
w
n
 
m
a
n
a
g
e
r
 
t
o
 
c
l
a
s
s
i
f
y
 
a
 
s
p
a
w
n
 
c
h
i
l
d
 
a
n
d
 
b
y
 
t
h
e
 
 
 
 
/
/
/
 
m
i
s
s
i
l
e
 
d
e
t
o
n
a
t
i
o
n
 
p
a
t
h
.
 
 
 
 
p
u
b
 
m
i
s
s
i
l
e
_
s
p
a
w
n
:
 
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
m
i
s
s
i
l
e
_
s
p
a
w
n
:
:
M
i
s
s
i
l
e
S
p
a
w
n
R
u
l
e
s
,
 
 
 
 
/
/
/
 
`
[
C
o
m
b
a
t
D
a
m
a
g
e
]
 
C
4
D
e
l
a
y
=
`
 
(
`
R
u
l
e
s
+
0
x
1
7
5
0
`
)
,
 
m
i
n
u
t
e
s
:
 
R
e
a
d
D
o
u
b
l
e
 
 
 
 
/
/
/
 
(
`
0
x
0
0
6
6
C
D
A
2
`
)
 
w
i
t
h
 
t
h
e
 
f
i
e
l
d
 
a
s
 
i
t
s
 
d
e
f
a
u
l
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
 
 
 
 
/
/
/
 
s
e
t
s
 
t
o
 
0
.
0
3
 
(
`
0
x
0
0
6
6
7
5
F
0
`
)
.
 
O
n
l
y
 
t
h
e
 
C
4
 
p
l
a
n
t
 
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
 
(
[
`
S
e
l
f
:
:
c
4
_
d
e
l
a
y
_
f
r
a
m
e
s
`
]
,
 
[
`
S
e
l
f
:
:
c
4
_
f
l
a
s
h
_
f
r
a
m
e
s
`
]
)
.
 
 
 
 
p
u
b
 
c
4
_
d
e
l
a
y
:
 
f
6
4
,
 
 
 
 
/
/
/
 
P
a
r
t
i
c
l
e
 
t
y
p
e
s
 
i
n
 
r
e
g
i
s
t
r
y
 
o
r
d
e
r
.
 
I
n
d
e
x
 
=
 
`
P
a
r
t
i
c
l
e
T
y
p
e
I
d
.
0
`
.
 
 
 
 
p
a
r
t
i
c
l
e
_
t
y
p
e
s
:
 
V
e
c
<
P
a
r
t
i
c
l
e
T
y
p
e
>
,
 
 
 
 
/
/
/
 
P
a
r
t
i
c
l
e
 
s
y
s
t
e
m
 
t
y
p
e
s
 
i
n
 
r
e
g
i
s
t
r
y
 
o
r
d
e
r
.
 
I
n
d
e
x
 
=
 
`
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
.
0
`
.
 
 
 
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
:
 
V
e
c
<
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
>
,
 
 
 
 
/
/
/
 
U
p
p
e
r
c
a
s
e
 
n
a
m
e
 
→
 
`
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
`
 
f
o
r
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
l
o
o
k
u
p
.
 
 
 
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
_
b
y
_
n
a
m
e
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
>
,
 
 
 
 
/
/
/
 
`
[
V
o
x
e
l
A
n
i
m
s
]
`
 
t
y
p
e
s
 
i
n
 
r
e
g
i
s
t
r
y
 
o
r
d
e
r
.
 
I
n
d
e
x
 
=
 
`
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
.
0
`
.
 
 
 
 
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
:
 
V
e
c
<
V
o
x
e
l
A
n
i
m
T
y
p
e
>
,
 
 
 
 
/
/
/
 
U
p
p
e
r
c
a
s
e
 
n
a
m
e
 
→
 
`
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
`
 
f
o
r
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
l
o
o
k
u
p
.
 
 
 
 
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
_
b
y
_
n
a
m
e
:
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
>
,
 
 
 
 
/
/
/
 
S
m
u
d
g
e
 
t
y
p
e
 
r
e
g
i
s
t
r
y
 
p
a
r
s
e
d
 
f
r
o
m
 
`
[
S
m
u
d
g
e
T
y
p
e
s
]
`
 
a
n
d
 
p
e
r
-
n
a
m
e
 
s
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
/
 
P
o
p
u
l
a
t
e
d
 
b
y
 
`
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
`
 
f
r
o
m
 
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
.
 
 
 
 
p
u
b
 
s
m
u
d
g
e
_
t
y
p
e
s
:
 
S
m
u
d
g
e
T
y
p
e
R
e
g
i
s
t
r
y
,
 
 
 
 
/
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
-
o
w
n
e
d
 
A
R
T
 
m
e
t
a
d
a
t
a
 
a
n
d
 
b
o
u
n
d
 
a
n
i
m
a
t
i
o
n
 
c
l
o
s
u
r
e
.
 
L
o
a
d
e
r
s
 
t
r
a
n
s
f
e
r
 
 
 
 
/
/
/
 
i
t
 
o
n
c
e
;
 
e
v
e
r
y
 
l
a
t
e
r
 
b
i
n
d
i
n
g
 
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
r
 
u
s
e
s
 
t
h
i
s
 
s
a
m
e
 
r
e
g
i
s
t
r
y
.
 
 
 
 
a
r
t
_
r
e
g
i
s
t
r
y
:
 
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
a
r
t
_
d
a
t
a
:
:
A
r
t
R
e
g
i
s
t
r
y
,
 
 
 
 
/
/
/
 
E
x
i
s
t
i
n
g
 
A
n
i
m
T
y
p
e
s
 
f
o
r
 
B
u
i
l
d
i
n
g
4
5
1
8
9
0
'
s
 
l
o
o
k
u
p
-
o
n
l
y
4
2
7
C
B
0
 
g
a
t
e
.
 
 
 
 
/
/
/
 
I
n
c
l
u
d
e
s
 
d
i
s
t
i
n
c
t
 
r
u
n
t
i
m
e
 
k
e
y
s
 
f
o
r
 
c
o
l
l
i
d
i
n
g
 
n
a
t
i
v
e
 
s
l
o
t
s
.
 
M
e
m
b
e
r
s
h
i
p
 
 
 
 
/
/
/
 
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
 
o
f
 
a
 
s
a
m
e
-
n
a
m
e
d
 
a
r
t
 
s
e
c
t
i
o
n
 
o
r
 
l
o
a
d
e
d
 
S
H
P
.
 
 
 
 
p
u
b
 
a
n
i
m
_
t
y
p
e
_
n
a
m
e
s
:
 
B
T
r
e
e
S
e
t
<
S
t
r
i
n
g
>
,
 
 
 
 
/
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
 
r
e
g
i
s
t
r
y
 
r
e
c
e
i
p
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
i
s
 
t
y
p
e
 
a
c
t
u
a
l
l
y
 
r
e
a
c
h
e
d
 
a
 
 
 
 
/
/
/
 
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
 
f
i
x
e
d
-
A
R
T
 
R
e
a
d
I
N
I
 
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
i
n
a
l
 
r
u
l
e
s
 
p
a
s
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
.
 
 
 
 
a
n
i
m
_
t
y
p
e
_
a
r
t
_
r
e
a
d
_
s
t
a
t
e
s
:
 
V
e
c
<
(
S
t
r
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
,
 
 
 
 
/
/
/
 
I
m
m
u
t
a
b
l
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
f
 
t
h
e
 
s
a
m
e
 
r
e
t
a
i
n
e
d
 
t
y
p
e
 
o
w
n
e
r
'
s
 
i
m
a
g
e
 
c
a
l
l
s
.
 
 
 
 
a
n
i
m
_
t
y
p
e
_
i
m
a
g
e
s
:
 
V
e
c
<
(
S
t
r
i
n
g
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
o
b
j
e
c
t
_
i
m
a
g
e
:
:
O
b
j
e
c
t
I
m
a
g
e
S
t
a
t
e
)
>
,
 
 
 
 
/
/
/
 
E
a
c
h
 
A
n
i
m
T
y
p
e
'
s
 
f
i
x
e
d
-
A
R
T
 
T
y
p
e
 
r
e
f
e
r
e
n
c
e
s
 
a
f
t
e
r
 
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
,
 
i
n
 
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
 
r
e
g
i
s
t
r
y
 
o
r
d
e
r
;
 
i
n
s
t
a
l
l
i
n
g
 
A
R
T
 
d
a
t
a
 
h
a
n
d
s
 
t
h
e
m
 
t
o
 
t
h
e
 
r
e
g
i
s
t
r
y
.
 
 
 
 
a
n
i
m
_
t
y
p
e
_
r
e
f
e
r
e
n
c
e
s
:
 
V
e
c
<
(
S
t
r
i
n
g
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
n
a
t
i
v
e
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
:
:
A
n
i
m
T
y
p
e
R
e
f
e
r
e
n
c
e
s
)
>
,
 
 
 
 
/
/
/
 
G
P
U
-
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
 
S
H
P
 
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
s
 
u
s
e
d
 
b
y
 
p
a
r
t
i
c
l
e
 
t
i
m
i
n
g
.
 
B
o
u
n
d
 
o
n
c
e
 
 
 
 
/
/
/
 
f
r
o
m
 
t
h
e
 
a
c
t
i
v
e
 
a
s
s
e
t
s
 
a
n
d
 
A
R
T
 
d
a
t
a
.
 
 
 
 
e
f
f
e
c
t
_
a
s
s
e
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
r
u
l
e
s
:
:
e
f
f
e
c
t
_
a
s
s
e
t
_
c
a
t
a
l
o
g
:
:
E
f
f
e
c
t
A
s
s
e
t
C
a
t
a
l
o
g
,
 
 
 
 
/
/
/
 
I
m
m
u
t
a
b
l
e
 
l
o
a
d
e
d
 
m
a
i
n
-
V
X
L
 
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
 
A
R
T
/
r
u
l
e
s
 
a
n
d
 
t
h
e
 
 
 
 
/
/
/
 
a
c
t
i
v
e
 
A
s
s
e
t
M
a
n
a
g
e
r
 
w
i
t
h
 
e
f
f
e
c
t
 
a
s
s
e
t
s
.
 
G
a
m
e
p
l
a
y
 
a
n
d
 
r
e
n
d
e
r
i
n
g
 
s
h
a
r
e
 
 
 
 
/
/
/
 
t
h
e
 
G
P
U
-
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
 
p
h
y
s
i
c
a
l
 
m
o
d
e
l
 
l
o
a
d
e
r
.
 
 
 
 
v
o
x
e
l
_
a
s
s
e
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
r
u
l
e
s
:
:
v
o
x
e
l
_
a
s
s
e
t
_
c
a
t
a
l
o
g
:
:
V
o
x
e
l
A
s
s
e
t
C
a
t
a
l
o
g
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
 
v
o
x
e
l
_
m
o
d
e
l
_
p
l
a
n
:
 
s
u
p
e
r
:
:
v
o
x
e
l
_
m
o
d
e
l
_
p
l
a
n
:
:
V
o
x
e
l
M
o
d
e
l
P
l
a
n
,
 
 
 
 
/
/
/
 
E
v
e
r
y
 
b
u
i
l
d
i
n
g
 
t
y
p
e
'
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
o
n
t
r
o
l
 
f
r
o
m
 
i
t
s
 
B
u
i
l
d
u
p
 
S
H
P
,
 
 
 
 
/
/
/
 
b
o
u
n
d
 
o
n
c
e
 
f
r
o
m
 
t
h
e
 
a
c
t
i
v
e
 
a
s
s
e
t
s
 
(
`
b
i
n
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
b
u
i
l
d
u
p
_
a
s
s
e
t
s
`
)
.
 
 
 
 
b
u
i
l
d
u
p
_
a
s
s
e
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
r
u
l
e
s
:
:
b
u
i
l
d
u
p
_
a
s
s
e
t
_
c
a
t
a
l
o
g
:
:
B
u
i
l
d
u
p
A
s
s
e
t
C
a
t
a
l
o
g
,
 
 
 
 
/
/
/
 
R
u
b
b
l
e
 
a
r
t
 
o
f
 
e
v
e
r
y
 
`
L
e
a
v
e
R
u
b
b
l
e
=
y
e
s
`
 
b
u
i
l
d
i
n
g
 
t
y
p
e
,
 
b
o
u
n
d
 
o
n
c
e
 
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
 
a
c
t
i
v
e
 
a
s
s
e
t
s
 
(
`
b
i
n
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
r
u
b
b
l
e
_
a
s
s
e
t
s
`
)
.
 
 
 
 
r
u
b
b
l
e
_
a
s
s
e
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
r
u
l
e
s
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
r
u
b
b
l
e
:
:
R
u
b
b
l
e
A
s
s
e
t
C
a
t
a
l
o
g
,
 
 
 
 
/
/
/
 
R
a
w
 
t
e
r
r
a
i
n
 
S
H
P
 
c
o
u
n
t
s
 
u
s
e
d
 
b
y
 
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
 
T
I
B
T
R
E
 
a
n
i
m
a
t
i
o
n
 
t
i
m
i
n
g
.
 
 
 
 
/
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
 
k
e
e
p
s
 
i
t
s
 
s
e
p
a
r
a
t
e
 
b
o
d
y
-
f
r
a
m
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
 
 
 
 
t
e
r
r
a
i
n
_
a
s
s
e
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
a
s
s
e
t
_
c
a
t
a
l
o
g
:
:
T
e
r
r
a
i
n
A
s
s
e
t
C
a
t
a
l
o
g
,
 
 
 
 
/
/
/
 
E
v
e
r
y
 
l
o
a
d
e
d
 
O
b
j
e
c
t
T
y
p
e
 
`
A
l
p
h
a
I
m
a
g
e
=
`
 
S
H
P
 
(
`
b
i
n
d
_
a
l
p
h
a
_
i
m
a
g
e
s
`
)
.
 
N
o
t
 
 
 
 
/
/
/
 
i
n
 
`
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
c
o
n
f
i
g
_
h
a
s
h
`
:
 
i
t
 
p
l
a
c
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
 
l
i
g
h
t
 
g
l
o
w
s
.
 
A
n
 
A
r
e
s
 
 
 
 
/
/
/
 
p
a
r
t
i
c
l
e
 
s
y
s
t
e
m
 
a
l
s
o
 
p
i
c
k
s
 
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
 
b
y
 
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
 
h
e
l
d
 
t
y
p
e
'
s
 
 
 
 
/
/
/
 
l
o
a
d
e
d
 
(
`
p
a
r
t
i
c
l
e
s
:
:
a
r
e
s
_
s
y
s
t
e
m
`
)
,
 
w
h
i
c
h
 
`
f
i
l
e
_
i
n
p
u
t
s
_
h
a
s
h
`
 
f
o
l
d
s
.
 
 
 
 
a
l
p
h
a
_
i
m
a
g
e
s
:
 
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
a
l
p
h
a
_
i
m
a
g
e
_
a
s
s
e
t
s
:
:
A
l
p
h
a
I
m
a
g
e
C
a
t
a
l
o
g
,
 
 
 
 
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
 
i
m
m
u
t
a
b
l
e
 
p
e
r
-
o
b
j
e
c
t
 
a
n
i
m
a
t
i
o
n
 
t
i
m
i
n
g
 
c
a
t
a
l
o
g
.
 
G
a
m
e
p
l
a
y
 
r
e
a
d
s
 
 
 
 
/
/
/
 
t
h
i
s
 
r
u
l
e
s
-
o
w
n
e
d
 
r
e
s
o
u
r
c
e
 
d
i
r
e
c
t
l
y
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
 
c
a
n
n
o
t
 
r
e
p
l
a
c
e
 
t
i
m
i
n
g
 
 
 
 
/
/
/
 
o
n
 
a
n
 
i
n
d
i
v
i
d
u
a
l
 
f
r
a
m
e
.
 
 
 
 
a
n
i
m
a
t
i
o
n
_
s
e
q
u
e
n
c
e
s
:
 
B
T
r
e
e
M
a
p
<
S
t
r
i
n
g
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
a
n
i
m
a
t
i
o
n
_
s
e
q
u
e
n
c
e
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
S
e
t
>
,
 
 
 
 
/
/
/
 
E
a
c
h
 
o
b
j
e
c
t
 
h
a
n
d
l
e
'
s
 
`
a
n
i
m
a
t
i
o
n
_
s
e
q
u
e
n
c
e
s
`
 
e
n
t
r
y
 
(
b
y
 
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
 
 
 
 
/
/
/
 
c
a
n
o
n
i
c
a
l
 
i
d
)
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
 
b
y
 
n
a
m
e
 
n
e
e
d
s
 
n
o
 
s
t
r
i
n
g
 
s
e
a
r
c
h
.
 
D
e
r
i
v
e
d
:
 
 
 
 
/
/
/
 
e
v
e
r
y
 
w
r
i
t
e
r
 
o
f
 
t
h
e
 
c
a
t
a
l
o
g
 
r
e
b
u
i
l
d
s
 
i
t
;
 
n
e
v
e
r
 
h
a
s
h
e
d
.
 
 
 
 
a
n
i
m
a
t
i
o
n
_
s
e
q
u
e
n
c
e
_
b
y
_
h
a
n
d
l
e
:
 
V
e
c
<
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
a
n
i
m
a
t
i
o
n
_
s
e
q
u
e
n
c
e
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
S
e
t
>
>
,
 
 
 
 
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
 
U
n
i
t
T
y
p
e
 
f
i
x
e
d
-
A
R
T
 
r
e
a
d
 
s
t
a
t
e
.
 
T
h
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
 
c
a
t
a
l
o
g
 
d
e
r
i
v
e
s
 
 
 
 
/
/
/
 
i
t
s
 
s
u
p
p
o
r
t
e
d
 
f
r
a
m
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
 
h
e
r
e
;
 
a
s
s
e
t
 
i
n
s
t
a
l
l
a
t
i
o
n
 
n
e
v
e
r
 
r
e
r
e
a
d
s
 
i
t
.
 
 
 
 
u
n
i
t
_
s
h
p
_
r
e
a
d
_
s
t
a
t
e
s
:
 
B
T
r
e
e
M
a
p
<
S
t
r
i
n
g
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
s
h
p
_
v
e
h
i
c
l
e
_
s
e
q
u
e
n
c
e
:
:
U
n
i
t
S
h
p
R
e
a
d
S
t
a
t
e
>
,
 
 
 
 
/
/
/
 
P
e
r
-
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
u
r
 
t
a
b
l
e
 
p
a
r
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
 
`
[
<
M
i
s
s
i
o
n
N
a
m
e
>
]
`
 
s
e
c
t
i
o
n
s
 
 
 
 
/
/
/
 
(
R
a
t
e
/
A
A
R
a
t
e
 
+
 
N
o
T
h
r
e
a
t
/
Z
o
m
b
i
e
/
R
e
c
r
u
i
t
a
b
l
e
/
P
a
r
a
l
y
z
e
d
/
R
e
t
a
l
i
a
t
e
/
S
c
a
t
t
e
r
)
.
 
 
 
 
p
u
b
 
m
i
s
s
i
o
n
_
c
o
n
t
r
o
l
:
 
M
i
s
s
i
o
n
C
o
n
t
r
o
l
,
 
 
 
 
/
/
/
 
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
 
h
a
s
h
 
o
f
 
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
e
d
 
s
o
u
r
c
e
 
I
N
I
 
(
R
U
L
E
S
M
D
,
 
o
p
t
i
o
n
a
l
 
 
 
 
/
/
/
 
L
A
N
G
R
U
L
E
,
 
s
e
l
e
c
t
e
d
 
m
o
d
e
,
 
t
h
e
n
 
t
h
e
 
m
a
p
'
s
 
r
u
l
e
s
-
s
h
a
p
e
d
 
p
a
s
s
)
 
t
h
i
s
 
R
u
l
e
S
e
t
 
 
 
 
/
/
/
 
w
a
s
 
b
u
i
l
t
 
f
r
o
m
.
 
U
n
l
i
k
e
 
a
 
 
 
 
/
/
/
 
r
e
g
i
s
t
r
y
-
o
n
l
y
 
h
a
s
h
 
i
t
 
i
s
 
s
e
n
s
i
t
i
v
e
 
t
o
 
s
c
a
l
a
r
 
v
a
l
u
e
 
o
v
e
r
r
i
d
e
s
,
 
s
o
 
i
t
 
c
a
n
 
 
 
 
/
/
/
 
g
a
t
e
 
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
-
l
o
g
/
s
n
a
p
s
h
o
t
 
p
l
a
y
b
a
c
k
 
a
g
a
i
n
s
t
 
a
 
m
i
s
m
a
t
c
h
e
d
 
r
u
l
e
s
 
s
e
t
.
 
L
i
v
e
s
 
o
n
 
 
 
 
/
/
/
 
`
R
u
l
e
S
e
t
`
 
(
i
n
 
`
r
u
l
e
s
/
`
)
 
s
o
 
`
s
i
m
/
`
 
c
a
n
 
r
e
a
d
 
i
t
 
w
i
t
h
o
u
t
 
a
n
 
a
p
p
-
l
a
y
e
r
 
d
e
p
.
 
 
 
 
s
o
u
r
c
e
_
i
n
i
_
h
a
s
h
:
 
u
6
4
,
}
/
/
/
 
S
o
u
r
c
e
 
f
o
r
 
t
h
e
 
s
h
a
r
e
d
 
s
o
u
n
d
 
b
i
n
d
e
r
.
 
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
 
u
s
e
s
 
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
 
p
r
o
c
e
s
s
/
/
/
 
r
e
c
e
i
p
t
;
 
s
y
n
t
h
e
t
i
c
 
t
e
s
t
s
 
c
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
l
y
 
s
u
p
p
l
y
 
a
 
b
a
r
e
 
I
N
I
 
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
/
/
/
 
n
a
t
i
v
e
 
r
e
g
i
s
t
r
y
.
 
T
h
e
r
e
 
i
s
 
o
n
e
 
b
i
n
d
i
n
g
 
i
m
p
l
e
m
e
n
t
a
t
i
o
n
 
f
o
r
 
b
o
t
h
 
i
n
p
u
t
s
.
#
[
d
o
c
(
h
i
d
d
e
n
)
]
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
 
e
n
u
m
 
S
o
u
n
d
R
e
f
e
r
e
n
c
e
S
o
u
r
c
e
<
'
a
>
 
{
 
 
 
 
P
r
o
c
e
s
s
e
d
(
&
'
a
 
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
s
)
,
 
 
 
 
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
 
 
 
 
F
i
x
t
u
r
e
(
&
'
a
 
I
n
i
F
i
l
e
)
,
}
i
m
p
l
<
'
a
>
 
F
r
o
m
<
&
'
a
 
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
s
>
 
f
o
r
 
S
o
u
n
d
R
e
f
e
r
e
n
c
e
S
o
u
r
c
e
<
'
a
>
 
{
 
 
 
 
f
n
 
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
 
&
'
a
 
P
r
o
c
e
s
s
e
d
R
u
l
e
s
L
a
y
e
r
s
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
P
r
o
c
e
s
s
e
d
(
v
a
l
u
e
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
 
F
r
o
m
<
&
'
a
 
I
n
i
F
i
l
e
>
 
f
o
r
 
S
o
u
n
d
R
e
f
e
r
e
n
c
e
S
o
u
r
c
e
<
'
a
>
 
{
 
 
 
 
f
n
 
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
 
&
'
a
 
I
n
i
F
i
l
e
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
F
i
x
t
u
r
e
(
v
a
l
u
e
)
 
 
 
 
}
}
i
m
p
l
<
'
a
>
 
S
o
u
n
d
R
e
f
e
r
e
n
c
e
S
o
u
r
c
e
<
'
a
>
 
{
 
 
 
 
f
n
 
i
n
i
(
s
e
l
f
)
 
-
>
 
&
'
a
 
I
n
i
F
i
l
e
 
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
P
r
o
c
e
s
s
e
d
(
p
r
o
c
e
s
s
e
d
)
 
=
>
 
p
r
o
c
e
s
s
e
d
.
i
n
i
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
S
e
l
f
:
:
F
i
x
t
u
r
e
(
i
n
i
)
 
=
>
 
i
n
i
,
 
 
 
 
 
 
 
 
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
u
l
e
s
_
o
_
z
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
r
u
l
e
s
_
o
_
z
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
m
a
p
_
l
i
g
h
t
i
n
g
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
 
m
a
p
_
l
i
g
h
t
i
n
g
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
r
u
l
e
s
_
o
_
z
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
n
a
m
e
_
l
o
o
k
u
p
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
 
n
a
m
e
_
l
o
o
k
u
p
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
r
u
l
e
s
_
o
_
z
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
g
l
o
b
a
l
_
p
r
o
m
o
t
i
o
n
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
 
g
l
o
b
a
l
_
p
r
o
m
o
t
i
o
n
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
r
u
l
e
s
_
o
_
z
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
r
e
s
_
s
c
r
i
p
t
_
c
o
n
v
e
r
s
i
o
n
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
r
e
s
_
s
c
r
i
p
t
_
c
o
n
v
e
r
s
i
o
n
_
t
e
s
t
s
;