/
/
!
 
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
 
g
a
m
e
 
s
t
a
t
e
,
 
o
b
j
e
c
t
 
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
 
o
r
d
e
r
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
y
s
t
e
m
s
.
/
/
!
/
/
!
 
P
o
s
i
t
i
o
n
s
 
c
o
m
m
o
n
l
y
 
u
s
e
 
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
 
a
r
i
t
h
m
e
t
i
c
.
 
M
e
c
h
a
n
i
s
m
s
 
w
h
o
s
e
 
n
a
t
i
v
e
/
/
!
 
s
e
m
a
n
t
i
c
s
 
r
e
q
u
i
r
e
 
f
l
o
a
t
i
n
g
 
p
o
i
n
t
 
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
 
n
u
m
e
r
i
c
 
b
e
h
a
v
i
o
r
/
/
!
 
(
f
o
r
 
e
x
a
m
p
l
e
 
`
b
o
u
n
c
e
`
 
a
n
d
 
`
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
`
)
;
 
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
 
b
e
h
a
v
i
o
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
/
/
!
 
p
r
e
s
e
r
v
i
n
g
 
e
a
c
h
 
m
e
c
h
a
n
i
s
m
'
s
 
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
,
 
w
i
d
t
h
s
 
a
n
d
 
R
N
G
 
o
r
d
e
r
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
 
s
u
p
p
l
i
e
s
 
a
u
t
h
o
r
e
d
 
r
u
l
e
s
/
a
r
t
 
d
a
t
a
.
 
N
a
t
i
v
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
 
r
u
l
e
s
 
a
n
d
/
/
!
 
c
o
n
s
t
a
n
t
s
 
c
a
r
r
y
 
e
v
i
d
e
n
c
e
 
n
e
a
r
 
t
h
e
i
r
 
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
;
 
s
e
e
 
A
G
E
N
T
S
.
m
d
.
/
/
!
/
/
!
 
#
#
 
K
e
y
 
t
y
p
e
s
/
/
!
 
-
 
`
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
`
 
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
 
a
n
d
 
o
b
j
e
c
t
 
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
/
/
!
 
-
 
`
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
`
 
b
i
n
d
s
 
t
h
a
t
 
s
t
a
t
e
 
t
o
 
m
a
t
c
h
 
r
u
l
e
s
 
a
n
d
 
m
a
p
 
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
/
/
!
 
-
 
`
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
`
 
h
o
l
d
s
 
o
n
e
 
t
e
c
h
n
o
'
s
 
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
 
a
n
d
 
r
u
n
t
i
m
e
 
s
t
a
t
e
.
/
/
!
 
-
 
S
y
s
t
e
m
s
 
i
n
c
l
u
d
e
 
m
o
v
e
m
e
n
t
,
 
c
o
m
b
a
t
,
 
h
a
r
v
e
s
t
i
n
g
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
 
s
i
m
/
 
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
 
r
u
l
e
s
/
,
 
m
a
p
/
 
a
n
d
 
u
t
i
l
/
.
/
/
!
 
-
 
s
i
m
/
 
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
 
o
r
 
n
e
t
/
.
/
/
!
 
-
 
C
o
m
m
a
n
d
s
 
e
n
t
e
r
 
a
n
d
 
o
u
t
p
u
t
s
 
l
e
a
v
e
 
t
h
r
o
u
g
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
 
A
P
I
s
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
/
/
!
 
 
 
c
o
n
s
u
m
e
s
 
s
t
a
t
e
 
w
i
t
h
o
u
t
 
b
e
c
o
m
i
n
g
 
a
 
g
a
m
e
p
l
a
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
/
/
 
-
-
-
 
C
o
r
e
 
t
y
p
e
s
:
 
e
n
t
i
t
y
 
s
t
o
r
a
g
e
,
 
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
,
 
c
o
m
m
a
n
d
s
,
 
R
N
G
,
 
i
n
t
e
r
n
i
n
g
 
-
-
-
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
o
d
 
a
b
d
u
c
t
i
o
n
;
 
/
/
 
A
r
e
s
 
A
b
d
u
c
t
o
r
=
 
w
e
a
p
o
n
s
 
(
c
o
n
d
u
c
t
A
b
d
u
c
t
i
o
n
 
1
0
0
5
4
A
8
0
)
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
o
d
 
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
 
m
o
d
 
a
i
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
 
m
o
d
 
a
i
_
b
a
s
e
_
s
i
t
e
;
p
u
b
 
m
o
d
 
a
m
m
o
;
p
u
b
 
m
o
d
 
a
n
i
m
_
c
l
a
s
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
p
u
b
 
m
o
d
 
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
 
m
o
d
 
a
r
e
s
_
d
e
g
r
a
d
e
;
 
/
/
 
A
r
e
s
 
l
o
w
-
p
o
w
e
r
 
d
e
g
r
a
d
i
n
g
 
(
D
a
m
a
g
e
D
e
l
a
y
 
1
0
0
2
4
7
A
0
)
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
o
d
 
a
r
e
s
_
f
i
r
e
s
t
o
r
m
;
 
/
/
 
A
r
e
s
 
f
i
r
e
s
t
o
r
m
 
w
a
l
l
s
 
(
U
p
d
a
t
e
F
i
r
e
w
a
l
l
 
1
0
0
1
3
2
8
0
)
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
o
d
 
a
r
e
s
_
g
a
r
r
i
s
o
n
;
 
/
/
 
A
r
e
s
 
u
r
b
a
n
 
c
o
m
b
a
t
 
a
n
d
 
r
a
i
d
a
b
l
e
 
g
a
r
r
i
s
o
n
s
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
o
d
 
a
r
e
s
_
m
a
k
e
_
s
t
u
f
f
_
u
p
;
 
/
/
 
A
r
e
s
 
C
a
n
M
a
k
e
S
t
u
f
f
U
p
 
(
1
0
0
6
7
7
B
0
,
 
1
0
0
6
8
0
F
0
)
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
o
d
 
a
r
e
s
_
r
u
b
b
l
e
;
 
/
/
 
A
r
e
s
 
a
d
v
a
n
c
e
d
 
r
u
b
b
l
e
 
(
S
w
i
t
c
h
R
u
b
b
l
e
 
1
0
0
0
F
2
B
0
)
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
o
d
 
a
r
e
s
_
t
i
b
e
r
i
u
m
;
 
/
/
 
A
r
e
s
 
t
i
b
e
r
i
u
m
 
d
a
m
a
g
e
 
a
n
d
 
h
e
a
l
 
(
1
0
0
4
9
2
8
0
,
 
1
0
0
1
4
B
A
0
)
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
o
d
 
a
r
e
s
_
t
i
b
e
r
i
u
m
_
s
t
o
r
a
g
e
;
 
/
/
 
A
r
e
s
 
r
e
f
i
n
e
r
y
 
s
t
o
r
a
g
e
 
(
G
i
v
e
T
i
b
e
r
i
u
m
 
1
0
0
2
4
2
9
0
)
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
o
d
 
a
r
e
s
_
t
o
g
g
l
e
_
p
o
w
e
r
;
 
/
/
 
A
r
e
s
 
c
o
m
p
u
t
e
r
 
p
o
w
e
r
 
b
a
l
a
n
c
i
n
g
 
(
1
0
0
2
2
8
A
0
)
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
o
d
 
a
r
e
s
_
t
r
a
n
s
p
o
r
t
s
;
 
/
/
 
A
r
e
s
 
I
n
i
t
i
a
l
P
a
y
l
o
a
d
 
(
1
0
0
4
3
C
1
0
)
,
 
H
o
s
p
i
t
a
l
 
e
v
i
c
t
i
o
n
 
(
1
0
0
1
2
9
2
0
)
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
o
d
 
a
r
e
s
_
t
u
n
n
e
l
;
 
/
/
 
A
r
e
s
 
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
n
n
e
l
s
 
(
T
u
n
n
e
l
T
y
p
e
s
.
c
p
p
,
 
1
0
0
0
9
7
D
0
)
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
o
d
 
a
r
e
s
_
v
e
t
e
r
a
n
c
y
;
 
/
/
 
A
r
e
s
 
U
p
d
a
t
e
V
e
t
e
r
a
n
c
y
 
1
0
0
4
6
A
F
0
 
a
n
d
 
a
c
a
d
e
m
i
e
s
p
u
b
 
m
o
d
 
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
 
m
o
d
 
b
a
s
e
_
p
l
a
n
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
 
m
o
d
 
b
a
s
e
_
p
l
a
n
_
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
;
p
u
b
 
m
o
d
 
b
o
m
b
;
p
u
b
 
m
o
d
 
b
o
u
n
t
y
;
p
u
b
 
m
o
d
 
b
u
i
l
d
_
s
i
t
e
;
p
u
b
 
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
a
r
t
;
p
u
b
 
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
e
n
t
r
y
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
p
o
w
e
r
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
u
p
g
r
a
d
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
 
m
o
d
 
c
4
_
p
l
a
n
t
;
p
u
b
 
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
;
 
/
/
 
t
h
e
 
r
e
c
o
r
d
 
0
x
0
0
8
A
3
8
E
0
 
o
n
e
 
c
a
m
p
a
i
g
n
 
m
i
s
s
i
o
n
 
h
a
n
d
s
 
t
o
 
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
p
u
b
 
m
o
d
 
c
a
p
t
u
r
e
_
m
a
n
a
g
e
r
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
d
e
b
u
g
-
t
o
o
l
s
"
)
]
p
u
b
 
m
o
d
 
c
h
e
a
t
s
;
p
u
b
 
m
o
d
 
c
l
o
a
k
_
d
i
s
g
u
i
s
e
;
p
u
b
 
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
;
p
u
b
 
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
q
u
e
u
e
;
p
u
b
 
m
o
d
 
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
;
p
u
b
 
m
o
d
 
c
o
n
t
r
o
l
_
a
u
t
h
o
r
i
t
y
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
 
m
o
d
 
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
h
e
a
l
t
h
;
p
u
b
 
m
o
d
 
c
r
a
t
e
s
;
 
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
P
o
s
t
_
M
a
p
_
I
n
i
t
 
s
t
e
p
 
3
)
p
u
b
 
m
o
d
 
c
r
e
d
i
t
_
i
n
c
o
m
e
;
 
/
/
 
o
i
l
-
d
e
r
r
i
c
k
 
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
 
+
 
F
l
o
a
t
i
n
g
 
D
i
s
c
 
m
o
n
e
y
 
d
r
a
i
n
 
(
o
b
j
e
c
t
-
l
o
o
p
 
m
o
n
e
y
)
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
o
d
 
c
r
e
w
_
s
u
r
v
i
v
a
l
;
 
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
 
S
p
a
w
n
S
u
r
v
i
v
o
r
s
 
a
n
d
 
v
e
h
i
c
l
e
 
c
r
e
w
 
e
s
c
a
p
e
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
d
e
b
u
g
-
t
o
o
l
s
"
)
]
p
u
b
 
m
o
d
 
d
e
b
u
g
_
e
v
e
n
t
_
l
o
g
;
p
u
b
 
m
o
d
 
d
i
r
t
y
_
c
e
l
l
s
;
p
u
b
 
m
o
d
 
e
c
o
n
o
m
y
;
 
/
/
 
p
e
r
-
h
o
u
s
e
 
w
a
l
l
e
t
/
s
t
o
r
a
g
e
/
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
 
v
a
l
u
e
-
t
y
p
e
 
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
+
e
c
o
n
o
m
y
 
s
u
b
s
t
r
a
t
e
)
p
u
b
 
m
o
d
 
e
n
t
i
t
y
_
s
t
o
r
e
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
 
m
o
d
 
e
s
t
i
m
a
t
e
d
_
h
e
a
l
t
h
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
 
m
o
d
 
f
a
c
t
o
r
y
_
o
w
n
e
r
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
 
m
o
d
 
f
l
a
s
h
i
n
g
;
p
u
b
 
m
o
d
 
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
;
p
u
b
 
m
o
d
 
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
p
u
b
 
m
o
d
 
h
e
a
l
t
h
_
r
a
t
i
o
_
f
i
x
t
u
r
e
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
 
m
o
d
 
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
 
m
o
d
 
h
u
n
t
e
r
_
s
e
e
k
e
r
;
p
u
b
 
m
o
d
 
i
n
t
e
r
n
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
 
m
o
d
 
k
a
m
i
k
a
z
e
;
 
/
/
 
m
i
s
s
i
l
e
s
 
o
u
t
 
o
f
 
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
e
r
'
s
 
c
o
n
t
r
o
l
 
(
0
x
0
0
A
B
C
5
F
8
)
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
o
d
 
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
r
e
q
u
e
s
t
;
p
u
b
 
m
o
d
 
l
i
g
h
t
_
s
o
u
r
c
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
 
m
o
d
 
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
l
i
f
t
;
 
/
/
 
t
h
e
 
M
a
g
n
e
t
r
o
n
'
s
 
I
s
L
o
c
o
m
o
t
o
r
=
 
l
i
f
t
 
(
I
m
b
u
e
L
o
c
o
m
o
t
o
r
 
0
x
0
0
7
1
0
0
0
0
)
p
u
b
 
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
c
h
e
c
k
s
u
m
;
p
u
b
 
m
o
d
 
n
a
t
i
v
e
_
i
d
e
n
t
i
t
y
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
 
m
o
d
 
o
b
j
e
c
t
_
f
a
l
l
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
 
m
o
d
 
p
o
w
e
r
e
d
_
b
y
;
 
/
/
 
A
r
e
s
 
P
o
w
e
r
e
d
B
y
=
 
p
o
w
e
r
 
s
o
u
r
c
e
s
 
(
P
o
w
e
r
e
d
U
n
i
t
C
l
a
s
s
 
1
0
0
6
A
6
F
0
)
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
o
d
 
p
o
w
e
r
e
d
_
u
n
i
t
;
 
/
/
 
R
o
b
o
t
 
T
a
n
k
s
 
o
f
f
l
i
n
e
 
w
i
t
h
o
u
t
 
a
 
P
o
w
e
r
s
U
n
i
t
=
 
b
u
i
l
d
i
n
g
 
(
D
e
a
c
t
i
v
a
t
e
 
0
x
0
0
7
0
F
C
9
0
)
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
o
d
 
r
a
d
a
r
_
j
a
m
m
e
r
;
 
/
/
 
A
r
e
s
 
R
a
d
a
r
J
a
m
R
a
d
i
u
s
=
 
j
a
m
m
e
r
s
 
(
J
a
m
m
e
r
C
l
a
s
s
 
1
0
0
6
8
5
0
0
)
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
o
d
 
r
e
v
e
r
s
e
_
e
n
g
i
n
e
e
r
i
n
g
;
 
/
/
 
A
r
e
s
 
g
r
i
n
d
e
r
 
r
e
v
e
r
s
e
 
e
n
g
i
n
e
e
r
i
n
g
 
(
1
0
0
2
2
3
6
0
)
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
"
)
]
p
u
b
 
m
o
d
 
t
e
l
e
m
e
t
r
y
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
 
m
o
d
 
v
e
h
i
c
l
e
_
t
h
e
f
t
;
/
/
 
A
 
w
a
s
m
 
b
u
i
l
d
 
h
a
s
 
n
o
 
t
h
r
e
a
d
s
 
(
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
 
p
a
c
k
a
g
e
,
 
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
 
W
A
S
I
 
r
u
n
)
/
/
 
u
n
l
e
s
s
 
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
 
p
a
c
k
a
g
e
 
o
p
t
s
 
i
n
t
o
 
i
t
s
 
W
e
b
 
W
o
r
k
e
r
 
p
o
o
l
.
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
l
l
(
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
 
n
o
t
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
-
t
h
r
e
a
d
s
"
)
)
,
 
 
 
 
p
a
t
h
 
=
 
"
p
a
r
a
l
l
e
l
_
w
e
b
.
r
s
"
)
]
p
u
b
 
m
o
d
 
p
a
r
a
l
l
e
l
;
 
/
/
 
o
r
d
e
r
-
p
r
e
s
e
r
v
i
n
g
 
w
o
r
k
 
o
v
e
r
 
s
c
o
p
e
d
 
t
h
r
e
a
d
s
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
s
i
m
_
p
_
s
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
w
a
s
m
"
,
 
n
o
t
(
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
p
a
r
a
l
l
e
l
_
w
e
b
.
r
s
"
]
m
o
d
 
p
a
r
a
l
l
e
l
_
w
e
b
_
t
e
s
t
s
;
p
u
b
 
m
o
d
 
r
n
g
;
p
u
b
 
m
o
d
 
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
;
p
u
b
 
m
o
d
 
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
o
s
t
_
m
a
p
;
p
u
b
 
m
o
d
 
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
;
 
/
/
 
a
p
p
-
>
s
i
m
 
l
a
u
n
c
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
p
e
r
-
m
a
t
c
h
 
s
e
e
d
 
p
i
p
e
l
i
n
e
)
p
u
b
 
m
o
d
 
s
c
o
r
e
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
 
m
o
d
 
s
e
c
r
e
t
_
l
a
b
;
p
u
b
 
m
o
d
 
s
e
n
s
o
r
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
;
p
u
b
 
m
o
d
 
s
p
y
_
i
n
f
i
l
t
r
a
t
i
o
n
;
 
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
:
:
I
n
f
i
l
t
r
a
t
e
 
(
a
 
s
p
y
'
s
 
e
f
f
e
c
t
s
 
o
n
 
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
 
i
t
 
e
n
t
e
r
s
)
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
o
d
 
s
t
a
g
e
;
p
u
b
 
u
s
e
 
s
t
a
g
e
:
:
S
t
a
g
e
C
l
a
s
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
 
m
o
d
 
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
e
r
;
 
/
/
 
p
a
r
a
l
l
e
l
 
d
i
g
e
s
t
s
 
o
v
e
r
 
u
t
i
l
:
:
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
e
r
p
u
b
 
m
o
d
 
t
e
m
p
o
r
a
l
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
 
m
o
d
 
t
e
s
l
a
_
c
h
a
r
g
i
n
g
;
p
u
b
 
m
o
d
 
t
i
m
e
r
;
 
/
/
 
s
i
g
n
e
d
 
f
r
a
m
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
 
c
o
u
n
t
d
o
w
n
 
p
r
i
m
i
t
i
v
e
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
o
d
 
t
o
u
c
h
_
l
o
g
;
 
/
/
 
w
h
i
c
h
 
s
t
o
r
e
d
 
o
b
j
e
c
t
s
 
w
e
r
e
 
h
a
n
d
e
d
 
o
u
t
 
m
u
t
a
b
l
y
,
 
p
e
r
 
r
e
a
d
e
r
p
u
b
 
u
s
e
 
t
o
u
c
h
_
l
o
g
:
:
{
T
o
u
c
h
e
d
,
 
l
i
v
e
_
r
e
a
d
_
c
h
e
c
k
_
e
n
a
b
l
e
d
}
;
p
u
b
 
m
o
d
 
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
_
t
a
b
l
e
;
 
/
/
 
I
n
t
e
r
n
e
d
 
b
r
i
d
g
e
 
w
a
r
h
e
a
d
s
 
u
s
e
d
 
b
y
 
c
o
m
b
a
t
.
/
/
 
-
-
-
 
P
u
r
e
 
r
e
a
d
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
 
e
n
g
i
n
e
-
d
a
t
a
 
s
e
r
v
i
c
e
s
 
(
g
a
m
e
m
d
-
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
 
t
a
b
l
e
s
)
 
-
-
-
/
/
 
-
-
-
 
S
u
b
s
y
s
t
e
m
 
f
o
l
d
e
r
s
 
(
m
u
l
t
i
-
f
i
l
e
 
s
u
b
s
y
s
t
e
m
s
 
w
i
t
h
 
i
n
t
e
r
n
a
l
 
m
o
d
.
r
s
)
 
-
-
-
p
u
b
 
m
o
d
 
b
o
u
n
c
e
;
p
u
b
 
m
o
d
 
c
o
m
b
a
t
;
 
/
/
 
t
a
r
g
e
t
i
n
g
,
 
w
e
a
p
o
n
s
,
 
A
O
E
,
 
f
i
r
e
 
g
a
t
e
s
,
 
d
a
m
a
g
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
p
u
b
 
m
o
d
 
m
i
n
e
r
;
 
/
/
 
h
a
r
v
e
s
t
e
r
 
s
t
a
t
e
 
m
a
c
h
i
n
e
,
 
d
o
c
k
 
s
e
q
u
e
n
c
e
s
,
 
o
r
e
 
d
e
l
i
v
e
r
y
p
u
b
 
m
o
d
 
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
 
/
/
 
b
u
i
l
d
 
q
u
e
u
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
,
 
e
c
o
n
o
m
y
,
 
t
e
c
h
 
t
r
e
e
,
 
s
e
l
l
i
n
g
p
u
b
 
m
o
d
 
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
;
p
u
b
 
m
o
d
 
w
o
r
l
d
;
 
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
r
c
h
e
s
t
r
a
t
o
r
,
 
c
o
m
m
a
n
d
 
d
i
s
p
a
t
c
h
,
 
s
p
a
w
n
,
 
h
a
s
h
/
/
 
-
-
-
 
M
i
s
s
i
o
n
 
s
c
h
e
d
u
l
e
r
 
s
u
b
s
t
r
a
t
e
 
+
 
r
a
d
i
o
 
c
o
n
t
a
c
t
 
R
P
C
 
v
o
c
a
b
u
l
a
r
y
 
-
-
-
p
u
b
 
m
o
d
 
m
i
s
s
i
o
n
;
 
/
/
 
M
i
s
s
i
o
n
T
y
p
e
,
 
M
i
s
s
i
o
n
T
i
m
e
r
,
 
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
 
(
I
N
I
 
t
a
b
l
e
)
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
o
d
 
r
a
2
_
a
l
l
0
2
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
;
 
/
/
 
-
r
a
2
-
o
n
l
y
 
A
L
L
0
2
S
 
o
w
n
e
r
/
c
o
u
n
t
 
t
r
a
c
e
 
-
>
 
l
o
g
s
/
r
a
2
.
l
o
g
p
u
b
 
m
o
d
 
r
a
d
i
o
;
 
/
/
 
R
a
d
i
o
M
e
s
s
a
g
e
 
/
 
R
a
d
i
o
R
e
s
p
o
n
s
e
 
/
 
R
a
d
i
o
P
a
y
l
o
a
d
/
/
 
-
-
-
 
M
o
v
e
m
e
n
t
:
 
g
r
o
u
n
d
 
p
a
t
h
i
n
g
,
 
s
p
e
e
d
 
r
a
m
p
i
n
g
,
 
c
e
l
l
 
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
,
/
/
 
 
 
 
 
s
p
e
c
i
a
l
 
l
o
c
o
m
o
t
o
r
s
,
 
d
r
i
v
e
 
t
r
a
c
k
s
,
 
t
u
r
r
e
t
 
r
o
t
a
t
i
o
n
 
-
-
-
p
u
b
 
m
o
d
 
m
o
v
e
m
e
n
t
;
p
u
b
 
m
o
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
;
 
/
/
 
A
*
 
s
e
a
r
c
h
,
 
z
o
n
e
 
c
o
n
n
e
c
t
i
v
i
t
y
,
 
t
e
r
r
a
i
n
 
s
p
e
e
d
,
 
p
a
t
h
 
s
m
o
o
t
h
i
n
g
p
u
b
 
m
o
d
 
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
;
 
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
 
B
u
l
l
e
t
C
l
a
s
s
-
s
t
y
l
e
 
f
l
i
g
h
t
 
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
o
n
a
t
i
o
n
 
h
a
n
d
o
f
f
p
u
b
 
m
o
d
 
p
s
y
c
h
i
c
_
d
e
t
e
c
t
i
o
n
;
p
u
b
 
m
o
d
 
w
a
v
e
;
 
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
 
W
a
v
e
C
l
a
s
s
-
s
t
y
l
e
 
d
i
s
p
l
a
y
 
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
s
 
a
n
d
 
l
i
f
e
t
i
m
e
/
/
 
-
-
-
 
D
o
c
k
i
n
g
:
 
r
e
p
a
i
r
 
d
e
p
o
t
s
 
a
n
d
 
a
i
r
f
i
e
l
d
 
l
a
n
d
i
n
g
 
p
a
d
s
 
-
-
-
p
u
b
 
m
o
d
 
d
o
c
k
i
n
g
;
/
/
 
-
-
-
 
A
i
r
c
r
a
f
t
 
m
i
s
s
i
o
n
 
s
t
a
t
e
 
m
a
c
h
i
n
e
s
 
(
a
t
t
a
c
k
 
r
u
n
s
,
 
g
u
a
r
d
,
 
R
T
B
,
 
i
d
l
e
)
 
-
-
-
p
u
b
 
m
o
d
 
a
i
r
c
r
a
f
t
;
/
/
 
-
-
-
 
V
i
s
i
o
n
,
 
f
o
g
 
o
f
 
w
a
r
,
 
p
o
w
e
r
 
-
-
-
p
u
b
 
m
o
d
 
h
o
u
s
e
_
e
v
a
;
 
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
:
:
U
p
d
a
t
e
 
E
V
A
 
a
d
v
i
c
e
 
t
i
m
e
r
s
 
(
f
u
n
d
s
 
n
a
g
,
 
l
o
w
 
p
o
w
e
r
)
p
u
b
 
m
o
d
 
p
o
w
e
r
_
s
y
s
t
e
m
;
p
u
b
 
m
o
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
;
p
u
b
 
m
o
d
 
v
i
s
i
o
n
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
 
m
o
d
 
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
;
/
/
 
-
-
-
 
A
n
i
m
a
t
i
o
n
,
 
b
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
l
a
y
s
,
 
b
r
i
d
g
e
 
s
t
a
t
e
 
-
-
-
p
u
b
 
m
o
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
;
p
u
b
 
m
o
d
 
b
r
i
d
g
e
_
s
p
e
c
s
;
p
u
b
 
m
o
d
 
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
;
/
/
 
-
-
-
 
I
n
f
a
n
t
r
y
 
d
e
p
l
o
y
-
f
i
r
e
 
s
t
a
t
e
 
m
a
c
h
i
n
e
 
-
-
-
p
u
b
 
m
o
d
 
d
e
p
l
o
y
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
 
m
o
d
 
d
o
o
r
;
p
u
b
 
m
o
d
 
g
a
t
e
_
r
u
n
t
i
m
e
;
p
u
b
 
m
o
d
 
i
n
f
a
n
t
r
y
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
 
m
o
d
 
m
c
v
_
d
e
p
l
o
y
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
 
m
o
d
 
u
n
i
t
_
s
i
m
p
l
e
_
d
e
p
l
o
y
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
 
m
o
d
 
v
i
s
c
e
r
o
i
d
;
 
/
/
 
U
n
i
t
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
V
i
s
c
e
r
o
i
d
/
/
 
-
-
-
 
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
c
y
 
-
-
-
p
u
b
 
m
o
d
 
c
e
l
l
_
k
e
r
n
e
l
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
 
m
o
d
 
c
e
l
l
_
m
a
p
;
p
u
b
 
m
o
d
 
c
e
l
l
_
r
e
c
t
;
p
u
b
 
m
o
d
 
f
i
n
d
_
n
e
a
r
b
y
_
c
e
l
l
;
p
u
b
 
m
o
d
 
o
c
c
u
p
a
n
c
y
;
/
/
 
-
-
-
 
M
a
p
/
c
e
l
l
 
s
u
b
s
t
r
a
t
e
 
(
r
e
a
d
-
o
n
l
y
 
s
e
r
v
i
c
e
s
 
o
v
e
r
 
t
h
e
 
c
a
n
o
n
i
c
a
l
 
c
e
l
l
 
s
t
o
r
e
)
 
-
-
-
p
u
b
 
m
o
d
 
m
a
p
;
 
/
/
 
b
r
i
d
g
e
 
t
o
p
o
l
o
g
y
 
s
e
r
v
i
c
e
 
(
f
i
r
s
t
 
m
e
m
b
e
r
 
o
f
 
t
h
e
 
m
a
p
/
c
e
l
l
-
s
u
b
s
t
r
a
t
e
 
w
o
r
k
s
t
r
e
a
m
)
/
/
 
-
-
-
 
M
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
c
e
l
l
 
o
v
e
r
l
a
y
 
s
t
a
t
e
 
(
o
r
e
 
d
e
n
s
i
t
y
,
 
w
a
l
l
 
d
a
m
a
g
e
,
 
b
r
i
d
g
e
 
f
r
a
m
e
s
)
 
-
-
-
p
u
b
 
m
o
d
 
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
s
;
p
u
b
 
m
o
d
 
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
 
m
o
d
 
o
v
e
r
l
a
y
_
m
a
r
k
_
h
o
s
t
;
 
/
/
 
t
h
e
 
l
i
v
e
 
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
'
s
 
h
o
s
t
 
o
f
 
O
v
e
r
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
M
a
r
k
/
/
 
-
-
-
 
M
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
c
e
l
l
 
s
m
u
d
g
e
 
s
t
a
t
e
 
(
c
r
a
t
e
r
s
,
 
s
c
o
r
c
h
e
s
,
 
p
r
e
-
p
l
a
c
e
d
 
m
a
p
 
d
e
c
a
l
s
)
 
-
-
-
p
u
b
 
m
o
d
 
s
m
u
d
g
e
_
g
r
i
d
;
/
/
 
-
-
-
 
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
 
f
i
e
l
d
 
(
s
i
t
e
s
,
 
s
p
r
e
a
d
/
d
e
c
a
y
;
 
d
a
m
a
g
e
 
a
p
p
l
i
e
d
 
b
y
 
c
o
m
b
a
t
)
 
-
-
-
p
u
b
 
m
o
d
 
r
a
d
i
a
t
i
o
n
;
/
/
 
-
-
-
 
P
h
o
b
o
s
 
S
h
i
e
l
d
s
:
 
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
 
s
h
i
e
l
d
 
p
o
i
n
t
s
,
 
a
b
s
o
r
p
t
i
o
n
 
a
n
d
 
r
e
c
o
v
e
r
y
 
-
-
-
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
 
m
o
d
 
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
 
m
o
d
 
s
h
i
e
l
d
;
/
/
 
-
-
-
 
P
a
s
s
e
n
g
e
r
s
,
 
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
 
s
l
a
v
e
s
 
-
-
-
p
u
b
 
m
o
d
 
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
;
p
u
b
 
m
o
d
 
p
a
s
s
e
n
g
e
r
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
 
m
o
d
 
s
l
a
v
e
_
d
e
p
o
s
i
t
;
p
u
b
 
m
o
d
 
s
l
a
v
e
_
m
a
n
a
g
e
r
;
p
u
b
 
m
o
d
 
s
p
a
w
n
_
m
a
n
a
g
e
r
;
p
u
b
 
m
o
d
 
t
r
a
n
s
p
o
r
t
_
u
n
l
o
a
d
;
/
/
 
-
-
-
 
E
c
o
n
o
m
y
,
 
m
a
p
 
r
e
s
o
u
r
c
e
s
 
-
-
-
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
i
p
p
l
e
 
t
a
b
l
e
 
s
h
a
r
e
d
 
b
y
 
I
o
n
B
l
a
s
t
 
f
o
r
c
e
s
 
a
n
d
 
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
p
u
b
 
m
o
d
 
i
o
n
_
b
l
a
s
t
_
r
i
p
p
l
e
;
p
u
b
 
m
o
d
 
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
 
m
o
d
 
o
r
e
_
t
w
i
n
k
l
e
;
p
u
b
 
m
o
d
 
r
a
d
a
r
;
p
u
b
 
m
o
d
 
r
o
c
k
i
n
g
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
 
m
o
d
 
t
e
r
r
a
i
n
_
f
i
r
e
;
 
/
/
 
A
r
e
s
 
t
e
r
r
a
i
n
 
f
i
r
e
 
(
C
a
t
c
h
_
F
i
r
e
 
0
x
7
1
C
5
B
0
,
 
1
0
0
4
F
5
3
0
)
p
u
b
 
m
o
d
 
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
p
u
b
 
m
o
d
 
t
e
r
r
a
i
n
_
s
p
a
w
n
;
p
u
b
 
m
o
d
 
t
i
b
e
r
i
u
m
;
m
o
d
 
t
i
b
e
r
i
u
m
_
g
e
r
m
i
n
a
t
e
;
/
/
 
-
-
-
 
P
e
r
-
m
a
t
c
h
 
s
e
t
t
i
n
g
s
,
 
p
e
r
-
p
l
a
y
e
r
 
s
t
a
t
e
 
-
-
-
p
u
b
 
m
o
d
 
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
;
p
u
b
 
m
o
d
 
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
;
 
/
/
 
a
l
l
y
 
g
r
a
p
h
:
 
i
n
s
t
a
l
l
,
 
M
a
k
e
A
l
l
y
/
M
a
k
e
E
n
e
m
y
,
 
C
o
m
p
u
t
e
r
_
P
a
r
a
n
o
i
d
p
u
b
 
m
o
d
 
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
 
m
o
d
 
h
o
u
s
e
_
s
t
r
a
t
e
g
y
;
p
u
b
 
m
o
d
 
h
o
u
s
e
_
t
r
a
c
k
i
n
g
;
p
u
b
 
m
o
d
 
h
o
u
s
e
s
;
/
/
 
-
-
-
 
T
r
i
g
g
e
r
 
r
u
n
t
i
m
e
 
(
m
a
p
 
t
r
i
g
g
e
r
 
e
v
a
l
u
a
t
i
o
n
 
d
u
r
i
n
g
 
g
a
m
e
p
l
a
y
)
 
-
-
-
p
u
b
 
m
o
d
 
t
e
a
m
_
s
c
r
i
p
t
_
v
m
;
p
u
b
 
m
o
d
 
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
;
/
/
 
-
-
-
 
A
I
,
 
r
e
p
l
a
y
,
 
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
 
d
e
b
u
g
 
-
-
-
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
o
d
 
a
i
_
b
u
i
l
d
_
n
e
e
d
;
p
u
b
 
m
o
d
 
a
i
_
b
u
i
l
d
a
b
l
e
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
 
m
o
d
 
a
i
_
t
e
a
m
_
c
r
e
a
t
i
o
n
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
 
m
o
d
 
a
i
_
u
n
i
t
_
c
h
o
i
c
e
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
 
m
o
d
 
n
a
v
a
l
_
b
a
s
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
;
/// VERA's own computer player: the tactics above the native build queue.
pub(crate) mod vera_ai;
p
u
b
 
m
o
d
 
r
e
p
l
a
y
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
s
i
m
_
p
_
s
)
)
]
m
o
d
 
r
e
p
l
a
y
_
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
m
_
t
e
s
t
s
;
p
u
b
 
m
o
d
 
r
u
n
t
i
m
e
;
p
u
b
 
m
o
d
 
s
e
l
e
c
t
i
o
n
;
p
u
b
 
m
o
d
 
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
h
e
a
t
s
;
/
/
 
-
-
-
 
S
n
a
p
s
h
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
a
t
i
o
n
 
(
m
i
d
-
m
a
t
c
h
 
s
a
v
e
/
l
o
a
d
)
 
-
-
-
p
u
b
 
m
o
d
 
s
n
a
p
s
h
o
t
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
s
i
m
_
p
_
s
)
)
]
m
o
d
 
s
t
a
b
l
e
_
i
d
e
n
t
i
t
y
_
t
e
s
t
s
;
/
/
 
-
-
-
 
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
s
 
(
v
i
s
u
a
l
 
+
 
d
a
m
a
g
e
 
p
a
r
t
i
c
l
e
 
e
f
f
e
c
t
s
:
 
s
m
o
k
e
,
 
g
a
s
,
 
f
i
r
e
)
 
-
-
-
p
u
b
 
m
o
d
 
p
a
r
t
i
c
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
c
_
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
h
_
o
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
w
o
r
l
d
_
t
e
c
h
n
o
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
w
o
r
l
d
_
t
_
z
 
 
 
 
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
d
e
p
l
o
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
 
d
e
p
l
o
y
_
t
e
s
t
s
;
/
/
 
A
r
e
s
 
3
.
0
 
M
i
s
c
/
B
u
g
f
i
x
e
s
.
c
p
p
 
g
a
m
e
p
l
a
y
 
f
i
x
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
i
r
 
o
w
n
e
r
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
a
_
b
)
)
]
m
o
d
 
a
r
e
s
_
b
u
g
f
i
x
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
 
A
r
e
s
 
3
.
0
 
M
i
s
c
/
B
u
g
f
i
x
e
s
.
B
u
f
f
e
r
.
c
p
p
 
l
i
s
t
 
r
e
a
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
s
i
m
_
a
_
b
)
)
]
m
o
d
 
a
r
e
s
_
b
u
g
f
i
x
e
s
_
b
u
f
f
e
r
_
t
e
s
t
s
;
/
/
 
A
r
e
s
 
3
.
0
 
A
n
i
m
T
y
p
e
E
x
t
 
d
a
m
a
g
e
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
a
_
b
)
)
]
m
o
d
 
a
r
e
s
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
_
t
e
s
t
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
 
m
o
d
 
a
i
r
s
t
r
i
k
e
;