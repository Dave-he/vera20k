-
-
-
l
a
y
o
u
t
:
 
d
e
f
a
u
l
t
t
i
t
l
e
:
 
V
E
R
A
2
0
k
 
E
n
g
i
n
e
-
-
-
#
 
V
E
R
A
2
0
k
[
S
v
e
n
s
k
a
]
(
s
v
/
)
 
·
 
[
简
体
中
文
]
(
z
h
-
C
N
/
)
 
·
 
[
D
e
u
t
s
c
h
]
(
d
e
/
)
 
·
 
[
ا
ل
ع
ر
ب
ي
ة
]
(
a
r
/
)
 
·
 
[
Р
у
с
с
к
и
й
]
(
r
u
/
)
 
·
 
[
ไ
ท
ย
]
(
t
h
/
)
 
·
 
[
T
ü
r
k
ç
e
]
(
t
r
/
)
 
·
 
*
*
E
n
g
l
i
s
h
*
*
R
e
d
 
A
l
e
r
t
 
2
:
 
Y
u
r
i
'
s
 
R
e
v
e
n
g
e
 
—
 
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
 
s
c
r
a
t
c
h
 
i
n
 
R
u
s
t
.
A
 
s
h
o
r
t
 
m
a
p
 
o
f
 
t
h
e
 
c
o
d
e
.
 
I
f
 
i
t
 
d
i
s
a
g
r
e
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
o
d
e
,
 
t
h
e
 
c
o
d
e
 
i
s
 
r
i
g
h
t
.
 
E
a
c
h
 
m
o
d
u
l
e
'
s
 
`
/
/
!
`
 
h
e
a
d
e
r
 
s
a
y
s
 
w
h
a
t
 
i
t
 
d
o
e
s
 
a
n
d
 
w
h
a
t
 
i
t
 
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
.
#
#
 
T
h
e
 
c
o
d
e
S
o
u
r
c
e
 
p
a
t
h
s
 
b
e
l
o
w
 
a
r
e
 
u
n
d
e
r
 
`
s
r
c
/
`
.
 
T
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
a
s
 
t
w
o
 
c
r
a
t
e
s
:
-
 
`
v
e
r
a
2
0
k
-
c
o
r
e
`
 
(
`
s
r
c
/
C
a
r
g
o
.
t
o
m
l
`
)
 
c
o
n
t
a
i
n
s
 
a
s
s
e
t
s
,
 
r
u
l
e
s
,
 
m
a
p
s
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
,
 
 
n
e
t
w
o
r
k
i
n
g
,
 
s
h
a
r
e
d
 
u
t
i
l
i
t
i
e
s
 
a
n
d
 
t
h
e
 
h
e
a
d
l
e
s
s
/
s
k
i
r
m
i
s
h
 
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
s
.
-
 
`
v
e
r
a
2
0
k
`
 
(
`
C
a
r
g
o
.
t
o
m
l
`
)
 
c
o
n
t
a
i
n
s
 
t
h
e
 
a
p
p
,
 
r
e
n
d
e
r
e
r
,
 
U
I
,
 
a
u
d
i
o
,
 
a
s
s
e
t
 
t
o
o
l
s
 
a
n
d
 
 
g
a
m
e
 
e
x
e
c
u
t
a
b
l
e
.
 
I
t
 
r
e
-
e
x
p
o
r
t
s
 
c
o
r
e
'
s
 
m
o
d
u
l
e
s
.
-
 
`
s
i
m
/
`
 
—
 
a
l
l
 
g
a
m
e
 
s
t
a
t
e
 
a
n
d
 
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
 
g
a
m
e
p
l
a
y
.
-
 
`
r
e
n
d
e
r
/
`
 
—
 
t
h
e
 
w
g
p
u
 
r
e
n
d
e
r
e
r
.
-
 
`
a
p
p
/
`
 
—
 
w
i
n
d
o
w
,
 
i
n
p
u
t
,
 
l
o
a
d
i
n
g
 
a
n
d
 
s
a
v
i
n
g
;
 
w
i
r
e
s
 
s
i
m
,
 
r
e
n
d
e
r
,
 
u
i
,
 
a
u
d
i
o
 
a
n
d
 
n
e
t
 
t
o
g
e
t
h
e
r
.
-
 
`
u
i
/
`
 
—
 
m
e
n
u
s
,
 
d
i
a
l
o
g
s
,
 
i
n
-
g
a
m
e
 
s
c
r
e
e
n
s
 
a
n
d
 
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
.
-
 
`
a
u
d
i
o
/
`
 
—
 
s
o
u
n
d
 
e
f
f
e
c
t
s
 
a
n
d
 
m
u
s
i
c
.
-
 
`
n
e
t
/
`
 
—
 
L
A
N
 
a
n
d
 
o
n
l
i
n
e
 
U
D
P
 
t
r
a
n
s
p
o
r
t
,
 
r
e
l
i
a
b
l
e
 
d
e
l
i
v
e
r
y
 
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
i
z
e
d
 
c
o
m
m
a
n
d
 
e
x
c
h
a
n
g
e
.
 
 
[
N
e
t
w
o
r
k
i
n
g
.
m
d
]
(
N
e
t
w
o
r
k
i
n
g
.
m
d
)
 
d
e
s
c
r
i
b
e
s
 
h
o
w
 
L
A
N
 
a
n
d
 
o
n
l
i
n
e
 
p
l
a
y
 
w
o
r
k
.
-
 
`
r
u
l
e
s
/
`
 
—
 
t
h
e
 
r
e
t
a
i
l
 
I
N
I
 
f
i
l
e
s
 
a
n
d
 
t
h
e
i
r
 
l
a
y
e
r
s
.
-
 
`
m
a
p
/
`
 
—
 
m
a
p
s
,
 
t
h
e
a
t
e
r
s
,
 
t
e
r
r
a
i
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
 
a
n
d
 
t
h
e
 
r
a
n
d
o
m
 
m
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
.
-
 
`
a
s
s
e
t
s
/
`
 
—
 
p
a
r
s
e
r
s
 
f
o
r
 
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
i
l
e
 
f
o
r
m
a
t
s
 
(
`
.
m
i
x
`
,
 
`
.
s
h
p
`
,
 
`
.
v
x
l
`
,
 
`
.
p
a
l
`
,
 
B
i
n
k
 
v
i
d
e
o
 
a
n
d
 
m
o
r
e
)
.
-
 
`
u
t
i
l
/
`
,
 
`
a
s
s
e
t
_
t
o
o
l
s
/
`
 
a
n
d
 
`
b
i
n
/
`
 
—
 
s
h
a
r
e
d
 
h
e
l
p
e
r
s
,
 
a
s
s
e
t
 
i
n
s
p
e
c
t
i
o
n
 
a
n
d
 
e
x
t
r
a
 
p
r
o
g
r
a
m
s
.
#
#
 
H
o
w
 
i
t
 
f
i
t
s
 
t
o
g
e
t
h
e
r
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
`
 
(
`
s
r
c
/
s
i
m
/
w
o
r
l
d
/
m
o
d
.
r
s
`
)
 
o
w
n
s
 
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
 
s
t
a
t
e
.
`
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
`
 
b
i
n
d
s
 
i
t
 
t
o
 
m
a
t
c
h
 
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
 
`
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
)
`
 
a
d
v
a
n
c
e
s
t
h
e
 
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
 
f
r
a
m
e
 
p
h
a
s
e
s
.
T
h
e
 
a
p
p
 
t
u
r
n
s
 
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
 
i
n
t
o
 
c
o
m
m
a
n
d
s
 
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
.
 
A
f
t
e
r
 
e
a
c
h
 
f
r
a
m
e
 
i
t
 
h
a
n
d
s
 
t
h
e
 
n
e
w
 
s
t
a
t
e
 
t
o
 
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
 
a
n
d
 
p
l
a
y
s
 
t
h
e
 
s
o
u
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
 
p
r
o
d
u
c
e
d
.
 
R
e
n
d
e
r
i
n
g
 
o
n
l
y
 
r
e
a
d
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
a
t
e
,
 
a
n
d
 
`
s
i
m
/
`
 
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
s
 
o
n
 
`
r
e
n
d
e
r
/
`
,
 
`
u
i
/
`
,
 
`
a
u
d
i
o
/
`
 
o
r
 
`
n
e
t
/
`
.
!
[
A
p
p
l
i
c
a
t
i
o
n
 
s
e
n
d
s
 
c
o
m
m
a
n
d
s
 
t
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
,
 
w
h
i
c
h
 
r
e
t
u
r
n
s
 
w
o
r
l
d
 
s
t
a
t
e
;
 
a
p
p
l
i
c
a
t
i
o
n
 
s
e
n
d
s
 
d
r
a
w
 
d
a
t
a
 
t
o
 
r
e
n
d
e
r
i
n
g
.
]
(
i
m
a
g
e
s
/
a
r
c
h
i
t
e
c
t
u
r
e
.
p
n
g
)
#
#
 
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
m
T
h
e
 
s
a
m
e
 
s
t
a
t
e
,
 
i
n
p
u
t
s
 
a
n
d
 
r
a
n
d
o
m
 
s
e
e
d
 
m
u
s
t
 
g
i
v
e
 
t
h
e
 
s
a
m
e
 
r
e
s
u
l
t
 
o
n
 
e
v
e
r
y
 
p
l
a
t
f
o
r
m
 
a
n
d
 
C
P
U
.
-
 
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
 
m
a
t
h
 
p
r
e
f
e
r
s
 
`
S
i
m
F
i
x
e
d
`
 
f
i
x
e
d
-
p
o
i
n
t
 
o
v
e
r
 
f
l
o
a
t
s
.
-
 
T
h
r
e
e
 
r
a
n
d
o
m
 
s
t
r
e
a
m
s
 
m
a
t
c
h
 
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
'
s
 
t
h
r
e
e
 
g
e
n
e
r
a
t
o
r
s
.
 
A
 
d
r
a
w
 
o
n
 
t
h
e
 
w
r
o
n
g
 
s
t
r
e
a
m
 
c
h
a
n
g
e
s
 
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
 
d
r
a
w
.
-
 
O
b
j
e
c
t
s
 
t
a
k
e
 
t
h
e
i
r
 
t
u
r
n
s
 
i
n
 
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
'
s
 
a
c
t
i
v
e
-
o
b
j
e
c
t
 
o
r
d
e
r
.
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
 
t
h
e
 
w
h
o
l
e
 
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
 
1
5
 
f
r
a
m
e
s
 
f
o
r
 
i
t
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
 
r
e
p
l
a
y
l
o
g
;
 
t
e
s
t
s
 
a
n
d
 
b
e
n
c
h
m
a
r
k
s
 
c
a
n
 
h
a
s
h
 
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
 
h
a
s
 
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
e
r
-
f
r
a
m
e
 
s
y
n
c
 
c
h
e
c
k
s
u
m
,
 
w
i
t
h
 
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
 
e
x
c
h
a
n
g
e
 
a
n
d
 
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
 
h
a
n
d
l
e
d
 
b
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
,
 
s
e
s
s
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
 
c
o
m
m
a
n
d
 
o
w
n
e
r
s
.
#
#
 
F
e
a
t
u
r
e
 
d
o
c
s
-
 
[
C
a
m
p
a
i
g
n
 
m
a
n
i
f
e
s
t
s
]
(
c
a
m
p
a
i
g
n
-
m
a
n
i
f
e
s
t
.
m
d
)
 
c
o
v
e
r
s
 
s
t
a
g
e
s
,
 
r
o
l
e
s
,
 
c
a
r
r
y
-
o
v
e
r
,
 
l
o
c
a
l
 
c
h
e
c
k
s
 
a
n
d
 
r
o
o
m
 
s
e
t
u
p
.
-
 
[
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
]
(
a
u
t
o
-
r
e
p
a
i
r
.
m
d
)
:
 
t
i
c
k
 
i
t
 
i
n
 
O
p
t
i
o
n
s
 
a
n
d
 
y
o
u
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
 
s
t
a
r
t
 
r
e
p
a
i
r
i
n
g
 
b
y
 
t
h
e
m
s
e
l
v
e
s
.
-
 
[
C
o
l
o
u
r
-
v
i
s
i
o
n
 
f
i
l
t
e
r
]
(
c
o
l
o
r
-
v
i
s
i
o
n
-
c
o
n
f
i
g
.
m
d
)
:
 
t
h
e
 
`
[
V
E
R
A
]
 
C
o
l
o
r
V
i
s
i
o
n
M
o
d
e
=
`
 
w
h
o
l
e
-
v
i
e
w
p
o
r
t
 
d
a
l
t
o
n
i
z
a
t
i
o
n
 
o
p
t
i
o
n
.
-
 
[
E
n
d
-
g
a
m
e
 
s
c
r
e
e
n
s
]
(
i
n
i
-
e
n
d
-
g
a
m
e
-
s
c
r
e
e
n
s
.
m
d
)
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
 
c
a
r
d
,
 
i
t
s
 
t
h
e
m
e
 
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
'
s
 
o
w
n
 
a
r
t
.
-
 
[
F
e
r
r
y
 
o
r
d
e
r
]
(
f
e
r
r
y
.
m
d
)
:
 
p
r
e
s
s
 
J
 
a
n
d
 
c
l
i
c
k
 
a
 
d
r
o
p
 
s
p
o
t
 
t
o
 
h
a
v
e
 
a
 
t
r
a
n
s
p
o
r
t
 
c
a
r
r
y
 
u
n
i
t
s
 
t
h
e
r
e
 
a
n
d
 
c
o
m
e
 
b
a
c
k
 
f
o
r
 
m
o
r
e
.
-
 
[
F
o
r
m
a
t
i
o
n
 
l
i
n
e
]
(
f
o
r
m
a
t
i
o
n
-
l
i
n
e
.
m
d
)
:
 
h
o
l
d
 
F
 
a
n
d
 
d
r
a
g
 
w
i
t
h
 
t
h
e
 
l
e
f
t
 
b
u
t
t
o
n
 
t
o
 
l
i
n
e
 
a
 
g
r
o
u
p
 
u
p
 
a
l
o
n
g
 
a
 
d
r
a
w
n
 
l
i
n
e
.
-
 
[
H
e
a
l
t
h
-
s
t
r
i
p
 
m
o
d
e
s
]
(
h
e
a
l
t
h
-
b
a
r
s
.
m
d
)
:
 
t
h
e
 
`
[
V
E
R
A
]
 
H
e
a
l
t
h
B
a
r
s
=
`
 
c
l
i
e
n
t
 
o
p
t
i
o
n
.
-
 
[
R
A
2
 
M
o
d
e
]
(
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
:
 
t
i
c
k
 
i
t
 
i
n
 
O
p
t
i
o
n
s
 
t
o
 
p
l
a
y
 
o
r
i
g
i
n
a
l
 
R
e
d
 
A
l
e
r
t
 
2
 
f
r
o
m
 
t
h
e
 
n
e
x
t
 
s
t
a
r
t
.
-
 
[
L
o
b
b
y
 
p
l
a
y
e
r
 
c
o
l
o
u
r
s
]
(
s
k
i
r
m
i
s
h
-
c
o
l
o
r
s
.
m
d
)
:
 
t
h
e
 
t
h
i
r
t
y
 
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
,
 
a
n
d
 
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
 
f
o
r
 
a
 
m
o
d
'
s
 
o
w
n
.
-
 
[
I
n
t
e
r
f
a
c
e
 
l
a
y
o
u
t
]
(
i
n
t
e
r
f
a
c
e
-
l
a
y
o
u
t
.
m
d
)
:
 
`
v
e
r
a
u
i
.
i
n
i
`
,
 
a
 
m
o
d
'
s
 
o
w
n
 
p
l
a
c
e
s
 
f
o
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
,
 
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
'
s
 
p
a
r
t
s
.
-
 
[
C
o
m
p
u
t
e
r
 
p
l
a
y
e
r
s
 
p
i
c
k
 
t
h
e
 
n
e
a
r
e
s
t
 
e
n
e
m
y
]
(
a
i
-
n
e
a
r
e
s
t
-
e
n
e
m
y
.
m
d
)
:
 
t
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
 
A
I
N
e
a
r
e
s
t
E
n
e
m
y
=
`
 
r
u
l
e
s
 
k
e
y
 
t
h
a
t
 
s
t
o
p
s
 
e
v
e
r
y
 
c
o
m
p
u
t
e
r
 
p
l
a
y
e
r
 
i
n
 
a
 
f
r
e
e
-
f
o
r
-
a
l
l
 
f
r
o
m
 
c
h
o
o
s
i
n
g
 
t
h
e
 
h
u
m
a
n
 
a
s
 
i
t
s
 
e
n
e
m
y
.
-
 
[
J
u
m
p
j
e
t
s
 
l
a
n
d
 
b
e
s
i
d
e
 
a
 
t
a
k
e
n
 
c
e
l
l
]
(
j
u
m
p
j
e
t
-
l
a
n
d
-
n
e
a
r
b
y
.
m
d
)
:
 
t
h
e
 
`
[
J
u
m
p
j
e
t
C
o
n
t
r
o
l
s
]
 
L
a
n
d
N
e
a
r
b
y
=
`
 
r
u
l
e
s
 
k
e
y
 
t
h
a
t
 
s
e
n
d
s
 
a
 
N
i
g
h
t
h
a
w
k
 
r
e
f
u
s
e
d
 
i
t
s
 
l
a
n
d
i
n
g
 
c
e
l
l
 
t
o
 
t
h
e
 
n
e
a
r
e
s
t
 
c
l
e
a
r
 
o
n
e
.
-
 
[
S
m
o
o
t
h
 
J
u
m
p
j
e
t
 
f
a
c
i
n
g
]
(
j
u
m
p
j
e
t
-
s
m
o
o
t
h
-
f
a
c
i
n
g
.
m
d
)
:
 
t
h
e
 
`
[
J
u
m
p
j
e
t
C
o
n
t
r
o
l
s
]
 
S
m
o
o
t
h
F
a
c
i
n
g
=
`
 
r
u
l
e
s
 
k
e
y
 
t
h
a
t
 
s
t
o
p
s
 
a
 
N
i
g
h
t
h
a
w
k
'
s
 
b
o
d
y
 
s
n
a
p
p
i
n
g
 
a
t
 
t
a
k
e
-
o
f
f
 
a
n
d
 
u
n
l
o
a
d
.
-
 
[
L
e
v
e
l
 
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
 
d
e
c
k
s
]
(
l
e
v
e
l
-
b
r
i
d
g
e
-
d
e
c
k
s
.
m
d
)
:
 
a
 
h
i
g
h
 
b
r
i
d
g
e
 
k
e
e
p
s
 
o
n
e
 
d
e
c
k
 
h
e
i
g
h
t
,
 
s
o
 
a
 
m
a
p
 
c
a
n
 
r
u
n
 
i
t
 
o
v
e
r
 
a
 
v
a
l
l
e
y
 
o
r
 
a
 
s
l
o
p
e
.
-
 
[
M
i
n
i
m
a
p
 
b
e
a
c
o
n
s
]
(
m
i
n
i
m
a
p
-
b
e
a
c
o
n
s
.
m
d
)
:
 
t
i
c
k
 
i
t
 
i
n
 
O
p
t
i
o
n
s
,
 
p
r
e
s
s
 
B
 
a
n
d
 
c
l
i
c
k
 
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
 
t
o
 
p
l
a
c
e
 
a
 
b
e
a
c
o
n
 
f
a
r
 
a
w
a
y
.
-
 
[
M
e
n
u
 
r
e
f
e
r
e
n
c
e
]
(
m
e
n
u
-
r
e
f
e
r
e
n
c
e
.
m
d
)
:
 
e
v
e
r
y
 
p
a
g
e
 
a
n
d
 
m
e
n
u
 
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
 
o
p
e
n
,
 
i
n
 
o
r
 
o
u
t
 
o
f
 
a
 
m
a
t
c
h
,
 
w
i
t
h
 
w
h
e
r
e
 
e
a
c
h
 
s
e
t
t
i
n
g
 
i
s
 
s
a
v
e
d
.
-
 
[
M
a
p
 
f
o
r
m
a
t
]
(
m
a
p
-
f
o
r
m
a
t
.
m
d
)
:
 
b
i
g
g
e
r
 
m
a
p
s
 
a
n
d
 
m
a
p
s
 
f
o
r
 
u
p
 
t
o
 
3
0
 
p
l
a
y
e
r
s
,
 
f
o
r
 
p
e
o
p
l
e
 
w
h
o
 
w
r
i
t
e
 
m
a
p
 
e
d
i
t
o
r
s
 
a
n
d
 
t
o
o
l
s
.
-
 
[
P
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
]
(
p
r
i
m
a
r
y
-
r
o
t
a
t
i
o
n
.
m
d
)
:
 
s
e
l
e
c
t
 
s
e
v
e
r
a
l
 
f
a
c
t
o
r
i
e
s
 
a
n
d
 
p
r
e
s
s
 
I
 
t
o
 
h
a
v
e
 
t
h
e
m
 
t
a
k
e
 
t
u
r
n
s
 
b
e
i
n
g
 
t
h
e
 
p
r
i
m
a
r
y
.
-
 
[
R
a
n
d
o
m
 
m
a
p
 
E
x
t
r
a
s
]
(
r
a
n
d
o
m
-
m
a
p
-
e
x
t
r
a
s
.
m
d
)
:
 
s
h
a
r
e
 
c
o
d
e
s
,
 
p
r
e
s
e
t
s
 
a
n
d
 
c
h
o
i
c
e
s
 
t
h
a
t
 
a
d
d
 
t
o
 
a
 
g
e
n
e
r
a
t
e
d
 
m
a
p
,
 
a
n
d
 
`
R
M
G
M
D
.
I
N
I
 
[
E
x
t
r
a
s
]
`
 
f
o
r
 
a
 
m
o
d
'
s
 
o
w
n
.
-
 
[
E
x
t
e
r
n
a
l
 
l
a
u
n
c
h
e
s
]
(
s
p
a
w
n
.
m
d
)
:
 
`
v
e
r
a
2
0
k
 
-
-
p
r
o
b
e
`
 
a
n
d
 
`
-
-
g
e
n
e
r
a
t
e
-
m
a
p
`
,
 
w
h
i
c
h
 
a
 
l
a
u
n
c
h
e
r
 
r
u
n
s
 
b
e
f
o
r
e
 
a
 
`
-
S
P
A
W
N
`
 
m
a
t
c
h
,
 
a
n
d
 
t
h
e
 
b
r
o
w
s
e
r
'
s
 
`
p
r
o
b
e
(
)
`
 
a
n
d
 
`
g
e
n
e
r
a
t
e
_
m
a
p
(
)
`
.
-
 
[
R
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
]
(
r
e
l
a
t
i
o
n
-
c
o
l
o
u
r
s
.
m
d
)
:
 
p
r
e
s
s
 
A
l
t
+
A
 
t
o
 
d
r
a
w
 
y
o
u
r
 
s
i
d
e
 
b
l
u
e
,
 
y
o
u
r
 
a
l
l
i
e
s
 
g
r
e
e
n
 
a
n
d
 
y
o
u
r
 
e
n
e
m
i
e
s
 
r
e
d
.
- [Shared goal field](shared-goal-field.md): the `[VERA] SharedGoalField=` rules key that gives the units of a mass order one reverse search for their common goal.
-
 
[
S
H
P
 
b
u
i
l
d
i
n
g
 
t
u
r
r
e
t
s
]
(
i
n
i
-
s
h
p
-
t
u
r
r
e
t
-
a
n
i
m
s
.
m
d
)
:
 
t
h
e
 
r
u
l
e
s
 
k
e
y
s
 
f
o
r
 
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
u
r
r
e
t
 
d
r
a
w
n
 
a
s
 
a
 
3
2
-
f
r
a
m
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
.
-
 
[
S
i
d
e
b
a
r
 
b
u
i
l
d
-
l
i
s
t
 
c
o
l
u
m
n
s
]
(
s
i
d
e
b
a
r
-
c
o
l
u
m
n
s
.
m
d
)
:
 
t
h
e
 
O
p
t
i
o
n
s
 
l
i
s
t
 
t
h
a
t
 
l
a
y
s
 
t
h
r
e
e
 
t
o
 
f
i
v
e
 
b
u
i
l
d
 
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
o
w
 
i
n
s
i
d
e
 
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
'
s
 
o
w
n
 
w
i
d
t
h
.
-
 
[
S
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
o
d
e
s
]
(
s
k
i
r
m
i
s
h
-
c
h
e
a
t
s
.
m
d
)
 
l
e
t
 
y
o
u
 
g
r
a
n
t
 
c
r
e
d
i
t
s
,
 
r
e
v
e
a
l
 
t
h
e
 
m
a
p
 
a
n
d
 
s
p
a
w
n
 
v
e
h
i
c
l
e
s
 
i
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
.
-
 
[
T
e
r
r
a
i
n
 
d
e
f
o
r
m
a
t
i
o
n
]
(
t
e
r
r
a
i
n
-
d
e
f
o
r
m
a
t
i
o
n
.
m
d
)
:
 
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
 
G
a
m
e
 
O
p
t
i
o
n
s
 
b
o
x
 
t
h
a
t
 
l
e
t
s
 
e
x
p
l
o
s
i
o
n
s
 
d
e
n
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
 
a
n
d
 
n
u
k
e
s
 
l
e
a
v
e
 
c
r
a
t
e
r
s
.
-
 
[
S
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
 
L
i
m
i
t
]
(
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
l
i
m
i
t
.
m
d
)
:
 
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
 
G
a
m
e
 
O
p
t
i
o
n
s
 
s
l
i
d
e
r
 
t
h
a
t
 
a
l
l
o
w
s
 
u
p
 
t
o
 
2
0
 
o
f
 
e
a
c
h
 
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
 
e
a
c
h
 
c
h
a
r
g
i
n
g
 
i
t
s
 
o
w
n
 
s
h
o
t
,
 
a
n
d
 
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
P
e
r
B
u
i
l
d
i
n
g
=
`
 
k
e
y
.
-
 
[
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
 
r
e
t
a
i
l
 
l
e
a
v
e
s
 
o
f
f
]
(
d
o
r
m
a
n
t
-
s
t
o
c
k
-
r
u
l
e
s
.
m
d
)
:
 
`
A
s
s
a
u
l
t
e
r
=
`
,
 
`
C
a
n
D
e
t
o
n
a
t
e
T
i
m
e
B
o
m
b
=
`
 
a
n
d
 
o
t
h
e
r
 
g
a
m
e
m
d
 
k
e
y
s
 
o
n
l
y
 
a
 
m
o
d
 
o
r
 
m
a
p
 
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
.
-
 
[
T
i
b
e
r
i
a
n
 
S
u
n
 
I
o
n
 
C
a
n
n
o
n
]
(
t
s
-
i
o
n
-
c
a
n
n
o
n
.
m
d
)
:
 
`
T
y
p
e
=
I
o
n
C
a
n
n
o
n
`
,
 
t
h
e
 
T
i
b
e
r
i
a
n
 
S
u
n
 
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
h
a
t
 
f
i
r
e
s
 
a
n
 
i
o
n
 
b
l
a
s
t
 
a
t
 
a
 
c
e
l
l
,
 
w
h
i
c
h
 
a
 
m
o
d
 
o
r
 
m
a
p
 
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
 
b
y
 
l
i
s
t
i
n
g
 
i
t
.