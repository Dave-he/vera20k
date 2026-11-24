#
 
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
 
t
h
r
e
a
d
G
o
a
l
:
 
r
u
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
 
o
n
 
i
t
s
 
o
w
n
 
t
h
r
e
a
d
 
s
o
 
t
h
a
t
 
d
r
a
w
i
n
g
 
k
e
e
p
s
 
i
t
s
 
f
r
a
m
e
r
a
t
e
 
w
h
e
n
 
a
 
t
i
c
k
 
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
 
t
h
e
 
f
r
a
m
e
 
b
u
d
g
e
t
.
 
I
n
 
a
 
1
v
2
9
 
s
k
i
r
m
i
s
h
 
a
 
t
i
c
k
a
t
 
a
b
o
u
t
 
2
,
0
0
0
 
o
b
j
e
c
t
s
 
c
o
s
t
s
 
a
b
o
u
t
 
2
5
 
m
s
 
a
g
a
i
n
s
t
 
a
 
2
2
 
m
s
 
s
t
e
p
.
 
W
h
e
n
 
t
h
e
 
t
i
c
k
a
n
d
 
t
h
e
 
d
r
a
w
 
s
h
a
r
e
d
 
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
,
 
t
h
e
 
f
r
a
m
e
 
r
a
t
e
 
f
e
l
l
 
t
o
 
a
b
o
u
t
 
3
0
.
W
i
t
h
 
i
t
s
 
o
w
n
 
t
h
r
e
a
d
,
 
a
 
s
l
o
w
 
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
l
o
w
s
 
o
n
l
y
 
g
a
m
e
 
t
i
m
e
:
 
t
h
e
 
c
a
m
e
r
a
,
t
h
e
 
c
u
r
s
o
r
 
a
n
d
 
t
h
e
 
i
n
t
e
r
f
a
c
e
 
k
e
e
p
 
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
,
 
w
h
i
l
e
 
o
b
j
e
c
t
s
 
m
o
v
e
 
o
n
c
e
a
 
t
i
c
k
,
 
a
s
 
t
h
e
y
 
a
l
w
a
y
s
 
d
r
a
w
 
t
h
e
i
r
 
c
u
r
r
e
n
t
 
s
t
a
t
e
 
(
`
R
e
n
d
e
r
P
o
s
e
`
)
.
T
h
i
s
 
c
h
a
n
g
e
s
 
n
o
 
g
a
m
e
p
l
a
y
.
 
E
v
e
r
y
 
p
h
a
s
e
 
m
u
s
t
 
k
e
e
p
 
`
s
i
m
-
b
e
n
c
h
 
-
-
f
r
a
m
e
-
h
a
s
h
e
s
`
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
r
a
m
e
 
b
y
 
f
r
a
m
e
.
#
#
 
W
h
e
r
e
 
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
 
c
o
u
p
l
e
d
T
h
e
 
s
t
a
r
t
i
n
g
 
p
o
i
n
t
,
 
b
e
f
o
r
e
 
p
h
a
s
e
 
0
;
 
t
h
e
 
p
h
a
s
e
s
 
b
e
l
o
w
 
t
a
k
e
 
e
a
c
h
 
a
p
a
r
t
.
1
.
 
*
*
F
r
a
m
e
 
l
o
o
p
*
*
 
(
`
a
p
p
/
f
r
a
m
e
.
r
s
`
 
`
r
e
n
d
e
r
_
f
r
a
m
e
`
)
.
 
E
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
 
p
r
e
p
a
r
e
s
 
 
 
i
n
t
e
r
p
o
l
a
t
i
o
n
,
 
t
h
e
n
 
r
u
n
s
 
`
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
,
 
t
h
e
n
 
d
r
a
w
s
.
 
C
a
t
c
h
-
u
p
 
r
u
n
s
 
 
 
u
p
 
t
o
 
8
 
t
i
c
k
s
 
o
r
 
8
 
m
s
 
p
e
r
 
f
r
a
m
e
 
(
`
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
s
`
 
`
p
e
r
m
i
t
s
_
c
a
t
c
h
_
u
p
`
)
.
 
A
 
 
 
h
i
d
d
e
n
 
w
i
n
d
o
w
 
k
e
e
p
s
 
t
i
c
k
i
n
g
 
w
i
t
h
o
u
t
 
d
r
a
w
i
n
g
 
(
`
h
a
n
d
l
e
r
.
r
s
`
 
`
a
b
o
u
t
_
t
o
_
w
a
i
t
`
)
.
2
.
 
*
*
M
i
d
-
t
i
c
k
 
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
*
*
 
(
`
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
.
r
s
`
,
 
i
m
p
l
e
m
e
n
t
e
d
 
b
y
 
 
 
`
a
p
p
/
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
/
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
.
r
s
`
 
`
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
`
)
.
 
T
h
e
s
e
 
r
u
n
 
i
n
 
 
 
n
a
t
i
v
e
 
o
r
d
e
r
 
*
i
n
s
i
d
e
*
 
a
 
t
i
c
k
,
 
a
n
d
 
t
h
e
y
 
c
a
n
n
o
t
 
b
e
c
o
m
e
 
p
o
s
t
-
t
i
c
k
 
e
v
e
n
t
s
:
 
 
 
-
 
`
S
o
u
n
d
B
o
u
n
d
a
r
y
`
 
p
l
a
y
s
 
t
h
e
 
r
e
a
c
h
e
d
 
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
 
a
t
 
o
n
c
e
.
 
G
a
t
t
l
i
n
g
 
S
t
o
p
 
m
u
s
t
 
 
 
 
 
f
i
n
i
s
h
 
b
e
f
o
r
e
 
R
e
p
o
r
t
'
s
 
M
a
i
n
 
d
r
a
w
,
 
a
s
 
i
n
 
g
a
m
e
m
d
,
 
w
h
e
r
e
 
s
o
u
n
d
 
a
n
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
h
a
r
e
 
o
n
e
 
M
a
i
n
 
R
N
G
.
 
 
 
-
 
`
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
`
 
l
e
t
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
:
:
U
p
d
a
t
e
`
 
(
`
4
F
8
6
0
F
`
/
`
4
F
8
7
3
6
`
)
 
 
 
 
 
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
 
E
V
A
 
v
o
i
c
e
.
 
T
h
e
 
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
s
 
u
n
t
i
l
 
V
o
x
 
i
s
 
i
d
l
e
.
 
 
 
-
 
`
L
o
c
a
l
P
l
a
n
n
i
n
g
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
l
e
a
v
e
_
p
l
a
n
n
i
n
g
`
 
r
e
t
u
r
n
s
 
a
 
c
o
m
m
a
n
d
 
i
n
t
o
 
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
 
f
r
a
m
e
 
(
`
H
o
u
s
e
4
F
C
1
E
E
`
)
.
 
 
 
-
 
`
N
e
t
w
o
r
k
C
o
m
m
a
n
d
B
o
u
n
d
a
r
y
`
 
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
 
`
Q
u
e
u
e
_
A
I
`
 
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
 
t
h
e
 
 
 
 
 
c
h
e
c
k
s
u
m
 
r
e
c
o
r
d
 
a
n
d
 
c
o
m
p
a
r
e
,
 
b
o
t
h
 
i
n
s
i
d
e
 
t
h
e
 
f
r
a
m
e
.
 
 
 
-
 
T
h
e
 
r
e
m
a
i
n
i
n
g
 
e
f
f
e
c
t
s
 
a
r
e
 
t
h
e
 
r
a
d
a
r
 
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
 
s
e
t
t
e
r
,
 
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
 
 
 
 
 
a
n
d
 
r
e
s
u
m
e
,
 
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
i
o
n
 
s
t
r
i
p
 
a
n
d
 
t
h
e
 
`
b
e
f
o
r
e
_
l
o
g
i
c
`
 
s
a
v
e
.
3
.
 
*
*
D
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
 
l
i
v
e
 
s
t
a
t
e
.
*
*
 
A
b
o
u
t
 
8
6
 
n
o
n
-
t
e
s
t
 
s
i
t
e
s
 
i
n
 
`
a
p
p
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
`
 
 
 
r
e
a
d
 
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
 
d
i
r
e
c
t
l
y
:
 
e
n
t
i
t
i
e
s
,
 
d
i
s
p
l
a
y
 
l
a
y
e
r
s
,
 
f
o
g
,
 
t
e
r
r
a
i
n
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
 
a
n
i
m
s
,
 
p
a
r
t
i
c
l
e
s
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
s
 
a
n
d
 
h
o
u
s
e
s
.
 
I
n
t
e
r
p
o
l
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
 
 
 
o
n
l
y
 
p
r
e
v
i
o
u
s
 
a
n
d
 
c
u
r
r
e
n
t
 
p
o
s
e
s
.
 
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
 
i
s
 
n
o
t
 
`
C
l
o
n
e
`
.
4
.
 
*
*
T
h
e
 
a
p
p
 
w
r
i
t
e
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
 
t
i
c
k
*
*
 
a
t
 
a
b
o
u
t
 
5
4
 
s
i
t
e
s
 
i
n
 
 
 
1
9
 
f
i
l
e
s
:
 
 
 
-
 
c
o
m
m
a
n
d
s
 
g
o
 
i
n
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
'
s
 
o
w
n
 
q
u
e
u
e
,
 
e
n
c
o
d
e
d
 
f
r
o
m
 
l
i
v
e
 
r
e
a
d
s
;
 
 
 
-
 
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
l
a
s
h
e
s
 
a
n
d
 
v
o
i
c
e
s
;
 
 
 
-
 
d
e
b
u
g
 
a
n
d
 
c
h
e
a
t
 
t
o
o
l
s
;
 
 
 
-
 
p
a
u
s
e
,
 
s
a
v
e
,
 
l
o
a
d
 
a
n
d
 
r
e
s
t
o
r
e
;
 
 
 
-
 
n
e
t
w
o
r
k
 
d
e
p
a
r
t
u
r
e
s
.
#
#
 
N
o
t
 
o
b
s
t
a
c
l
e
s
-
 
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
 
i
s
 
`
S
e
n
d
`
.
 
A
 
c
o
m
p
i
l
e
-
t
i
m
e
 
a
s
s
e
r
t
i
o
n
 
i
n
 
`
s
i
m
/
r
u
n
t
i
m
e
.
r
s
`
 
k
e
e
p
s
 
 
i
t
 
s
o
.
 
`
s
r
c
/
s
i
m
`
 
h
o
l
d
s
 
n
o
 
`
R
c
`
;
 
i
t
s
 
`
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
`
s
 
a
r
e
 
t
e
s
t
 
a
n
d
 
t
r
a
c
e
 
 
h
o
o
k
s
.
-
 
T
h
e
 
o
w
n
e
r
s
 
t
h
e
 
m
i
d
-
t
i
c
k
 
e
f
f
e
c
t
s
 
b
o
r
r
o
w
 
a
r
e
 
`
S
e
n
d
`
 
t
o
o
:
 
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
`
,
 
 
`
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
Q
u
e
u
e
`
,
 
`
M
a
t
c
h
S
e
s
s
i
o
n
`
,
 
`
L
i
v
e
C
o
m
m
a
n
d
S
e
s
s
i
o
n
`
,
 
 
`
P
l
a
n
n
i
n
g
I
n
p
u
t
S
t
a
t
e
`
,
 
`
S
e
l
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
`
,
 
`
C
l
i
e
n
t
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
s
`
 
a
n
d
 
 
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
C
l
o
c
k
`
.
 
A
 
c
o
m
p
i
l
e
-
t
i
m
e
 
p
r
o
b
e
 
c
h
e
c
k
e
d
 
t
h
i
s
 
w
h
e
n
 
t
h
i
s
 
p
l
a
n
 
w
a
s
 
 
w
r
i
t
t
e
n
;
 
p
h
a
s
e
 
1
 
s
h
o
u
l
d
 
a
s
s
e
r
t
 
i
t
 
w
h
e
r
e
 
i
t
 
m
o
v
e
s
 
t
h
e
m
.
-
 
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
 
M
a
i
n
 
R
N
G
 
i
s
 
o
u
t
s
i
d
e
 
s
a
v
e
s
 
a
n
d
 
t
h
e
 
s
t
a
t
e
 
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
'
s
 
c
e
l
l
 
 
(
`
s
i
m
/
r
n
g
.
r
s
`
 
`
M
a
i
n
R
n
g
`
)
 
i
s
 
`
A
r
c
<
M
u
t
e
x
<
_
>
>
`
,
 
d
r
a
w
n
 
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
 
a
n
d
 
 
t
h
e
 
a
u
d
i
o
 
o
u
t
p
u
t
 
t
h
r
e
a
d
;
 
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
 
o
w
n
s
 
i
t
s
 
M
a
i
n
 
a
s
 
a
 
p
l
a
i
n
 
`
S
i
m
R
n
g
`
.
 
 
O
n
l
y
 
t
h
e
 
o
r
d
e
r
 
o
f
 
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
 
d
r
a
w
s
 
(
v
o
i
c
e
s
,
 
l
a
s
e
r
 
j
i
t
t
e
r
)
 
c
a
n
 
d
i
f
f
e
r
 
 
f
r
o
m
 
a
 
s
i
n
g
l
e
-
t
h
r
e
a
d
e
d
 
r
u
n
.
-
 
C
o
m
m
a
n
d
s
 
a
r
e
 
a
l
r
e
a
d
y
 
s
c
h
e
d
u
l
e
d
 
b
y
 
f
r
a
m
e
,
 
s
o
 
r
e
p
l
a
y
s
 
a
n
d
 
l
o
c
k
s
t
e
p
 
d
o
 
n
o
t
 
 
d
e
p
e
n
d
 
o
n
 
w
h
e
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
 
s
u
b
m
i
t
s
 
t
h
e
m
.
#
#
 
P
l
a
n
#
#
#
 
P
h
a
s
e
 
0
:
 
d
r
a
w
i
n
g
 
n
e
v
e
r
 
w
r
i
t
e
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
-
 
[
x
]
 
M
a
i
n
 
d
r
a
w
s
 
t
a
k
e
 
a
 
s
h
a
r
e
d
 
r
e
f
e
r
e
n
c
e
 
(
`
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
`
)
.
-
 
[
x
]
 
R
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
 
l
e
a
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
 
o
n
c
e
 
p
e
r
 
f
r
a
m
e
 
 
(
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
d
i
r
t
y
`
,
 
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
 
 
T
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
 
o
w
n
 
`
R
a
d
a
r
T
e
r
r
a
i
n
B
a
c
k
l
o
g
`
 
o
w
n
s
 
r
e
t
r
y
 
a
n
d
 
a
c
k
n
o
w
l
e
d
g
e
m
e
n
t
.
-
 
[
x
]
 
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
 
S
e
n
d
`
 
i
s
 
a
s
s
e
r
t
e
d
 
a
t
 
c
o
m
p
i
l
e
 
t
i
m
e
.
-
 
[
x
]
 
N
o
 
`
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
_
m
u
t
(
)
`
 
r
e
m
a
i
n
s
 
u
n
d
e
r
 
`
a
p
p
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
`
 
o
r
 
 
`
r
e
n
d
e
r
`
.
-
 
[
x
]
 
D
r
a
w
i
n
g
 
c
a
n
n
o
t
 
r
e
a
c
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
'
s
 
o
b
j
e
c
t
s
:
 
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
a
m
e
 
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
 
(
p
h
a
s
e
 
2
)
,
 
a
n
d
 
d
e
b
u
g
 
b
u
i
l
d
s
 
d
r
a
w
 
 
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
 
f
r
o
m
 
a
 
c
o
p
y
 
w
h
o
s
e
 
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
e
 
p
a
n
i
c
s
 
o
n
 
a
 
r
e
a
d
.
 
 
`
r
e
n
d
e
r
_
g
a
m
e
`
 
i
t
s
e
l
f
 
s
t
i
l
l
 
t
a
k
e
s
 
`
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
`
.
#
#
#
 
P
h
a
s
e
 
1
:
 
a
 
t
i
c
k
 
t
h
a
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
T
h
e
 
h
o
s
t
 
l
i
v
e
s
 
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
 
p
r
o
c
e
s
s
,
 
l
i
k
e
 
t
h
e
 
t
h
r
e
a
d
 
i
t
 
b
e
c
o
m
e
s
.
 
S
e
v
e
r
a
l
o
w
n
e
r
s
 
a
 
t
i
c
k
 
r
e
a
c
h
e
s
 
a
r
e
 
p
r
o
c
e
s
s
 
g
l
o
b
a
l
s
 
i
n
 
g
a
m
e
m
d
,
 
s
o
 
t
h
e
y
 
s
u
r
v
i
v
e
 
l
a
u
n
c
h
a
n
d
 
l
o
a
d
:
 
t
h
e
 
c
h
e
c
k
s
u
m
 
r
i
n
g
 
`
B
0
4
4
7
4
`
 
i
s
 
o
n
e
.
 
A
 
h
o
s
t
 
t
h
a
t
 
l
i
v
e
d
 
a
n
d
 
d
i
e
d
 
w
i
t
h
e
a
c
h
 
s
c
e
n
a
r
i
o
 
c
o
u
l
d
 
n
o
t
 
h
o
l
d
 
t
h
e
m
.
M
o
v
i
n
g
 
e
v
e
r
y
 
c
l
i
e
n
t
 
o
w
n
e
r
 
i
n
t
o
 
t
h
e
 
h
o
s
t
 
d
o
e
s
 
n
o
t
 
w
o
r
k
:
 
t
h
e
 
s
o
u
n
d
 
p
l
a
y
e
r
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
 
t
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
 
t
h
e
 
i
n
p
u
t
 
s
t
a
t
e
 
a
r
e
 
s
h
a
r
e
d
 
w
i
t
h
 
m
e
n
u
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
a
n
d
 
t
h
e
 
U
I
.
 
I
n
s
t
e
a
d
,
 
a
 
t
i
c
k
 
t
h
a
t
 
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
o
s
e
 
o
w
n
e
r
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
t
a
r
t
s
.
 
I
t
 
r
e
c
o
r
d
s
 
w
h
a
t
 
i
t
 
w
r
i
t
e
s
,
 
a
n
d
 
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
 
r
e
c
o
r
d
 
i
n
 
o
r
d
e
r
 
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
(
`
a
p
p
/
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
/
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
.
r
s
`
)
:
-
 
*
*
S
o
u
n
d
*
*
 
i
s
 
n
o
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
 
m
i
d
-
t
i
c
k
.
 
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
r
e
a
d
y
 
p
l
a
y
s
 
e
v
e
r
y
 
 
s
o
u
n
d
 
f
a
c
t
 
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
 
u
n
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
e
s
 
l
o
o
p
i
n
g
 
s
o
u
n
d
 
 
p
o
s
i
t
i
o
n
s
.
-
 
*
*
T
h
e
 
r
a
d
a
r
 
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
 
c
u
e
,
 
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
i
o
n
 
s
t
r
i
p
'
s
 
r
e
q
u
e
s
t
 
c
l
e
a
r
 
a
n
d
 
 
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
 
t
e
x
t
*
*
 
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
,
 
t
h
e
n
 
a
p
p
l
i
e
d
 
i
n
 
o
r
d
e
r
 
a
f
t
e
r
 
t
h
e
 
t
i
c
k
.
-
 
*
*
P
l
a
n
n
i
n
g
 
M
o
d
e
*
*
:
 
t
h
e
 
f
l
a
g
 
i
s
 
t
a
k
e
n
 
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
.
 
L
e
a
v
i
n
g
 
i
t
 
i
s
s
u
e
s
 
 
t
h
e
 
s
a
m
e
 
P
L
A
N
C
O
M
M
I
T
 
(
`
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
p
l
a
n
_
c
o
m
m
i
t
_
c
o
m
m
a
n
d
`
)
,
 
a
n
d
 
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
 
l
e
a
v
e
s
 
i
t
s
 
o
w
n
 
p
l
a
n
n
e
r
 
a
f
t
e
r
 
t
h
e
 
t
i
c
k
.
-
 
*
*
T
h
e
 
o
u
t
c
o
m
e
-
v
o
i
c
e
 
w
a
i
t
*
*
 
p
o
l
l
s
 
a
 
c
o
p
y
 
o
f
 
t
h
e
 
w
a
i
t
 
w
i
t
h
 
t
h
e
 
v
o
i
c
e
 
s
t
a
t
e
 
 
t
a
k
e
n
 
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
.
 
I
t
 
m
o
v
e
s
 
o
n
l
y
 
w
a
l
l
 
t
i
m
e
.
-
 
*
*
S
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
 
a
n
d
 
r
e
s
u
m
e
 
e
f
f
e
c
t
s
*
*
 
g
o
 
t
o
 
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
'
s
 
 
`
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
`
,
 
a
s
 
o
n
 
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
 
p
a
t
h
.
O
n
l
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
 
o
r
d
e
r
 
m
o
v
e
s
:
 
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
 
r
a
d
a
r
 
c
u
e
 
f
o
l
l
o
w
 
t
h
e
 
t
i
c
k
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
t
e
r
l
e
a
v
i
n
g
 
w
i
t
h
 
i
t
.
 
R
e
p
l
a
y
 
p
l
a
y
b
a
c
k
,
 
a
 
c
a
m
p
a
i
g
n
'
s
 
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
t
i
l
l
 
n
e
e
d
 
t
h
e
 
l
e
n
t
 
o
w
n
e
r
s
.
 
T
h
o
s
e
 
f
r
a
m
e
s
 
s
t
a
y
 
o
n
 
t
h
e
b
o
r
r
o
w
i
n
g
 
p
a
t
h
 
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
a
p
p
l
i
e
s
`
)
.
 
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
'
s
`
Q
u
e
u
e
_
A
I
`
 
e
x
c
h
a
n
g
e
 
n
e
e
d
s
 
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
;
 
p
h
a
s
e
 
5
 
h
a
n
d
s
 
i
t
 
b
a
c
k
 
t
o
 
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
.
D
o
n
e
:
-
 
[
x
]
 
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
`
 
i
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
-
l
i
f
e
t
i
m
e
 
`
S
i
m
H
o
s
t
`
 
 
(
`
a
p
p
/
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
/
s
i
m
_
h
o
s
t
.
r
s
`
)
,
 
h
o
l
d
i
n
g
 
`
O
p
t
i
o
n
<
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
`
.
 
 
-
 
R
e
a
d
s
 
t
a
k
e
 
`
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
.
 
 
-
 
E
v
e
r
y
 
w
r
i
t
e
 
n
a
m
e
s
 
i
t
s
 
r
o
u
t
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
r
i
t
e
_
s
i
m
(
S
i
m
W
r
i
t
e
:
:
…
)
`
.
 
 
-
 
T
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
 
i
t
s
 
p
a
r
t
s
 
t
h
r
o
u
g
h
 
`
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
`
.
-
 
[
x
]
 
T
h
e
 
c
h
e
c
k
s
u
m
 
h
i
s
t
o
r
y
 
m
o
v
e
d
 
f
r
o
m
 
`
M
a
t
c
h
S
e
s
s
i
o
n
`
 
i
n
t
o
 
t
h
e
 
h
o
s
t
.
-
 
[
x
]
 
D
e
f
e
r
r
e
d
 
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
:
 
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
 
c
o
u
l
d
 
t
a
k
e
 
 
u
s
e
s
 
t
h
e
m
.
 
I
n
 
a
 
h
i
d
d
e
n
 
1
v
2
9
 
c
l
i
e
n
t
 
r
u
n
,
 
t
h
e
 
s
t
a
t
e
 
 
h
a
s
h
e
s
 
a
t
 
e
v
e
r
y
 
c
o
m
m
o
n
 
t
i
c
k
 
f
r
o
m
 
1
 
t
o
 
9
0
0
0
 
a
r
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
 
w
i
t
h
 
a
n
d
 
w
i
t
h
o
u
t
 
 
i
t
.
-
 
[
x
]
 
T
h
e
 
r
a
d
a
r
 
t
e
r
r
a
i
n
 
u
p
d
a
t
e
s
 
p
e
r
 
c
h
a
n
g
e
d
 
c
e
l
l
 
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
d
r
a
w
i
n
g
 
i
t
s
 
 
w
h
o
l
e
 
s
u
r
f
a
c
e
.
 
 
-
 
I
n
 
a
 
h
i
d
d
e
n
 
1
v
2
9
 
c
l
i
e
n
t
 
r
u
n
 
a
t
 
6
0
0
–
8
0
0
 
o
b
j
e
c
t
s
,
 
f
r
a
m
e
 
t
i
m
e
 
f
e
l
l
 
f
r
o
m
 
 
 
 
2
2
.
9
 
m
s
 
t
o
 
1
4
.
5
 
m
s
 
a
n
d
 
r
e
n
d
e
r
 
t
i
m
e
 
f
r
o
m
 
1
0
.
5
 
m
s
 
t
o
 
3
.
7
 
m
s
.
 
 
-
 
T
h
e
 
t
i
c
k
 
i
s
 
n
o
w
 
m
o
s
t
 
o
f
 
e
a
c
h
 
f
r
a
m
e
.
#
#
#
 
P
h
a
s
e
 
2
:
 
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
 
a
 
s
n
a
p
s
h
o
t
,
 
n
e
v
e
r
 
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
D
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
 
t
w
o
 
t
h
i
n
g
s
,
 
b
o
t
h
 
o
w
n
e
d
 
b
y
 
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
,
 
a
n
d
 
s
h
a
r
e
s
 
n
o
s
t
o
r
a
g
e
 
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
 
t
i
c
k
s
:
-
 
*
*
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
 
f
r
a
m
e
*
*
 
(
`
a
p
p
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
/
f
r
a
m
e
.
r
s
`
,
 
 
`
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
`
)
:
 
o
n
e
 
`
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
`
 
p
e
r
 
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
.
 
A
 
r
e
c
o
r
d
 
k
e
e
p
s
 
 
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
 
s
t
a
t
e
 
u
n
d
e
r
 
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
`
'
s
 
o
w
n
 
n
a
m
e
s
,
 
s
o
 
a
 
d
r
a
w
e
r
 
r
e
a
d
s
 
a
 
 
r
e
c
o
r
d
 
a
s
 
i
t
 
r
e
a
d
 
t
h
e
 
o
b
j
e
c
t
,
 
p
l
u
s
 
w
h
a
t
 
r
e
a
d
i
n
g
 
i
t
 
n
e
e
d
s
 
m
o
r
e
 
o
f
 
t
h
e
 
w
o
r
l
d
 
 
f
o
r
,
 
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
 
c
a
p
t
u
r
e
 
b
y
 
t
h
e
 
s
a
m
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
 
a
 
d
r
a
w
 
u
s
e
d
 
t
o
 
c
a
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
'
s
 
v
i
e
w
 
o
f
 
i
t
 
(
`
S
e
e
n
`
)
,
 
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
`
P
l
a
c
e
`
)
,
 
i
t
s
 
s
t
a
t
u
s
 
 
s
t
r
i
p
 
(
`
u
i
_
o
v
e
r
l
a
y
s
:
:
H
u
d
F
a
c
t
s
`
)
,
 
i
t
s
 
r
a
d
a
r
 
f
a
c
t
s
 
(
`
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
`
)
,
 
a
n
d
 
t
h
e
 
 
f
r
a
m
e
-
w
i
d
e
 
p
a
r
t
s
 
(
a
n
i
m
 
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
,
 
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
 
a
n
d
 
t
h
e
 
s
o
u
n
d
s
'
 
i
n
p
u
t
s
,
 
 
s
p
o
t
l
i
g
h
t
s
,
 
t
h
e
 
p
l
a
n
n
i
n
g
 
g
r
a
p
h
)
.
 
V
a
l
u
e
s
 
t
h
a
t
 
n
e
e
d
 
o
n
l
y
 
t
h
e
 
r
e
c
o
r
d
 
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
 
(
t
h
e
 
F
o
o
t
 
d
r
a
w
 
d
e
p
t
h
)
 
a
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
 
w
h
e
n
 
a
n
 
o
b
j
e
c
t
 
i
s
 
d
r
a
w
n
.
 
 
`
S
i
m
H
o
s
t
:
:
f
r
a
m
e
`
 
c
a
p
t
u
r
e
s
 
i
t
 
f
r
o
m
 
t
h
e
 
h
o
m
e
 
w
o
r
l
d
 
o
n
 
i
t
s
 
f
i
r
s
t
 
r
e
a
d
 
a
f
t
e
r
 
a
 
 
w
r
i
t
e
,
 
a
n
d
 
`
S
i
m
H
o
s
t
:
:
l
e
n
d
`
 
b
e
f
o
r
e
 
a
 
t
i
c
k
 
l
e
a
v
e
s
.
-
 
*
*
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
*
*
 
(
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
c
o
p
y
`
)
:
 
t
h
e
 
w
o
r
l
d
 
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
 
o
b
j
e
c
t
s
.
 
I
t
 
l
e
a
v
e
s
 
o
u
t
 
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
 
(
i
t
s
 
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
e
 
i
s
 
 
`
E
n
t
i
t
y
S
t
o
r
e
:
:
d
e
t
a
c
h
e
d
`
,
 
w
h
i
c
h
 
p
a
n
i
c
s
 
o
n
 
a
 
r
e
a
d
 
i
n
 
d
e
b
u
g
 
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
 
 
d
r
a
w
e
r
 
t
h
a
t
 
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
e
s
 
f
o
r
 
a
n
 
o
b
j
e
c
t
 
s
h
o
w
s
 
u
p
 
i
n
 
a
n
y
 
d
r
a
w
)
,
 
t
h
e
 
z
o
n
e
 
 
a
n
d
 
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
 
t
h
e
 
t
e
a
m
 
s
c
r
i
p
t
 
V
M
,
 
t
h
e
 
H
o
u
s
e
s
'
 
s
p
a
t
i
a
l
 
t
h
r
e
a
t
 
g
r
i
d
s
 
a
n
d
 
 
t
h
e
 
o
t
h
e
r
 
s
t
a
t
e
 
o
n
l
y
 
g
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
.
 
I
t
s
 
f
o
g
 
i
s
 
o
n
l
y
 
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
 
 
(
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
c
o
p
y
`
)
,
 
w
h
o
s
e
 
s
h
r
o
u
d
 
k
n
o
w
l
e
d
g
e
,
 
l
i
k
e
 
i
t
s
 
t
e
r
r
a
i
n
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
 
s
m
u
d
g
e
s
,
 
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
,
 
i
n
t
e
r
n
e
r
 
a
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
 
g
r
i
d
s
,
 
i
s
 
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
 
c
o
p
y
 
b
r
o
u
g
h
t
 
u
p
 
t
o
 
d
a
t
e
 
b
y
 
c
o
p
y
i
n
g
 
o
n
l
y
 
t
h
e
 
c
h
u
n
k
s
 
a
 
w
r
i
t
e
 
 
c
h
a
n
g
e
d
 
(
`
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
`
)
;
 
t
h
e
 
c
l
o
n
e
 
o
f
 
t
h
e
 
r
e
s
t
 
a
n
d
 
t
h
e
 
f
o
g
 
c
o
p
y
 
r
u
n
 
a
t
 
 
o
n
c
e
 
b
e
s
i
d
e
 
t
h
o
s
e
 
s
y
n
c
s
.
 
I
t
s
 
D
u
m
m
y
 
c
e
l
l
,
 
a
l
l
y
 
g
r
a
p
h
 
a
n
d
 
M
a
i
n
 
R
N
G
 
a
r
e
 
i
t
s
 
 
o
w
n
.
 
R
e
l
e
a
s
e
 
b
u
i
l
d
s
 
t
a
k
e
 
i
t
 
w
h
e
n
 
a
 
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
;
 
d
e
b
u
g
 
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
,
 
s
o
 
e
v
e
r
y
 
t
e
s
t
 
d
r
a
w
 
r
e
a
d
s
 
a
 
l
e
n
t
 
t
i
c
k
'
s
 
v
i
e
w
.
T
h
e
 
a
p
p
'
s
 
M
a
i
n
 
R
N
G
 
i
s
 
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
 
f
r
o
m
 
a
 
s
c
e
n
a
r
i
o
'
s
 
i
n
s
t
a
l
l
 
o
n
(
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
i
n
s
t
a
l
l
_
f
r
e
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
_
m
a
i
n
`
)
;
 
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
 
d
r
a
w
s
 
i
t
s
 
o
w
n
g
e
n
e
r
a
t
o
r
 
t
h
r
o
u
g
h
 
`
&
m
u
t
`
.
M
a
i
n
 
i
s
 
o
u
t
s
i
d
e
 
s
a
v
e
s
 
a
n
d
 
t
h
e
 
h
a
s
h
:
 
o
n
l
y
 
w
h
i
c
h
 
r
a
n
d
o
m
 
v
o
i
c
e
 
p
l
a
y
s
 
c
a
n
d
i
f
f
e
r
 
f
r
o
m
 
g
a
m
e
m
d
.
P
e
r
-
f
r
a
m
e
 
q
u
e
s
t
i
o
n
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
 
a
s
k
s
 
o
f
 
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
 
(
i
t
s
 
a
c
t
i
o
n
,
 
h
o
v
e
r
,
t
h
e
 
f
e
r
r
y
 
p
r
e
v
i
e
w
,
 
t
h
e
 
p
l
a
n
n
i
n
g
 
h
o
v
e
r
)
 
a
r
e
 
a
n
s
w
e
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
 
w
o
r
l
d
 
h
o
m
e
 
a
n
d
k
e
p
t
 
f
o
r
 
t
h
e
 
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
 
a
 
l
e
n
t
 
t
i
c
k
 
(
`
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
h
o
m
e
_
a
n
s
w
e
r
`
)
.
 
W
h
e
n
 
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
 
i
s
 
l
e
n
t
 
n
o
 
d
r
a
w
 
f
i
n
d
s
 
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
 
s
o
 
e
a
c
h
 
i
s
 
a
l
s
o
 
a
s
k
e
d
 
j
u
s
t
b
e
f
o
r
e
 
a
 
t
i
c
k
 
l
e
a
v
e
s
 
(
`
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
`
)
,
 
a
s
 
i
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
,
 
w
h
i
c
h
 
t
h
e
 
p
a
s
s
e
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
 
k
e
e
p
:
 
a
l
l
 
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
.
 
A
n
 
a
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
 
t
i
c
k
 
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
t
h
e
n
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
T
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
 
i
t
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
 
c
o
p
y
 
a
n
d
 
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
d
 
f
r
a
m
e
 
s
h
a
r
e
`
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
 
r
u
n
s
.
 
I
t
 
h
o
l
d
s
 
t
h
e
 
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
 
t
e
r
r
a
i
n
t
e
m
p
l
a
t
e
.
 
T
h
e
 
r
u
l
e
s
 
o
w
n
 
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
 
t
y
p
e
s
 
u
s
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
.
A
f
t
e
r
 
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
,
 
t
h
e
 
s
e
t
u
p
 
d
i
a
l
o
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
 
c
u
r
r
e
n
t
 
c
o
u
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
o
r
l
d
'
s
 
r
u
l
e
s
.
 
T
h
e
 
h
o
s
t
 
r
e
l
e
a
s
e
s
 
b
o
t
h
 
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
b
e
f
o
r
e
 
i
t
 
r
e
t
u
r
n
s
 
t
h
a
t
 
w
o
r
l
d
 
f
o
r
 
a
 
w
r
i
t
e
.
W
h
a
t
 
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
 
c
o
s
t
s
 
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
-
 
T
h
e
 
r
e
c
o
r
d
s
 
a
r
e
 
c
a
p
t
u
r
e
d
 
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
 
w
h
i
l
e
 
t
h
e
 
s
c
e
n
e
 
f
r
a
m
e
 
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
 
o
n
 
t
h
e
 
c
a
l
l
i
n
g
 
t
h
r
e
a
d
.
 
A
 
r
e
c
o
r
d
 
a
s
k
s
 
o
n
l
y
 
w
h
a
t
 
a
 
d
r
a
w
e
r
 
o
f
 
t
h
a
t
 
 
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
:
 
a
n
 
a
c
t
i
o
n
 
l
i
n
e
 
o
n
l
y
 
f
o
r
 
a
 
s
e
l
e
c
t
e
d
 
o
r
 
p
s
y
c
h
i
c
a
l
l
y
 
d
e
t
e
c
t
e
d
 
 
o
b
j
e
c
t
,
 
t
h
e
 
a
i
r
s
t
r
i
k
e
 
t
i
n
t
 
o
n
l
y
 
f
o
r
 
a
 
S
t
r
u
c
t
u
r
e
,
 
a
 
C
a
r
r
y
a
l
l
'
s
 
c
a
r
g
o
 
o
n
l
y
 
 
f
o
r
 
a
n
 
A
i
r
c
r
a
f
t
,
 
t
h
e
 
m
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
 
c
o
u
n
t
 
o
n
l
y
 
f
o
r
 
a
 
c
a
p
t
u
r
e
 
m
a
n
a
g
e
r
.
-
 
A
 
r
e
t
i
r
e
d
 
f
r
a
m
e
'
s
 
o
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
s
 
a
n
d
 
d
r
a
w
 
c
a
c
h
e
s
 
a
r
e
 
f
r
e
e
d
 
o
n
 
t
h
e
 
p
o
o
l
 
 
(
`
s
i
m
:
:
p
a
r
a
l
l
e
l
:
:
d
r
o
p
_
o
n
_
p
o
o
l
`
)
,
 
a
s
 
i
s
 
t
h
e
 
o
l
d
 
w
o
r
l
d
 
c
o
p
y
'
s
 
u
n
s
y
n
c
e
d
 
p
a
r
t
.
-
 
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
'
s
 
s
y
n
c
s
 
r
u
n
 
o
n
 
t
h
e
 
p
o
o
l
 
b
e
s
i
d
e
 
t
h
e
 
c
l
o
n
e
 
o
f
 
i
t
s
 
o
t
h
e
r
 
p
a
r
t
s
 
 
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
'
s
 
f
o
g
.
-
 
T
h
e
 
f
i
r
s
t
 
w
o
r
l
d
 
c
o
p
y
 
i
s
 
a
 
w
h
o
l
e
 
o
n
e
;
 
d
e
s
k
t
o
p
 
t
a
k
e
s
 
i
t
 
w
h
e
n
 
a
 
s
c
e
n
a
r
i
o
 
i
s
 
 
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
`
S
i
m
H
o
s
t
:
:
i
n
s
t
a
l
l
`
)
,
 
s
o
 
t
h
e
 
f
i
r
s
t
 
l
e
n
t
 
t
i
c
k
 
o
n
l
y
 
s
y
n
c
s
 
i
t
.
C
u
r
r
e
n
t
 
c
o
s
t
:
 
s
e
e
 
S
t
a
t
u
s
.
#
#
#
 
P
h
a
s
e
 
3
:
 
l
e
n
d
i
n
g
 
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
`
S
i
m
H
o
s
t
:
:
l
e
n
d
`
 
h
a
n
d
s
 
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
 
t
o
 
a
 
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
o
r
o
n
e
 
j
o
b
.
 
W
h
i
l
e
 
i
t
 
i
s
 
a
w
a
y
,
 
`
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
 
s
e
r
v
e
s
 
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
a
m
e
,
 
s
o
 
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
o
o
l
t
i
p
s
 
a
n
d
 
t
h
e
 
o
t
h
e
r
 
c
o
l
d
 
r
e
a
d
e
r
s
 
s
e
e
 
t
h
e
 
l
a
s
t
t
i
c
k
 
w
i
t
h
o
u
t
 
w
a
i
t
i
n
g
;
 
a
 
r
e
a
d
e
r
 
t
h
a
t
 
n
e
e
d
s
 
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
 
k
e
e
p
s
 
a
n
 
a
n
s
w
e
r
 
t
a
k
e
n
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
 
(
P
h
a
s
e
 
2
)
.
 
E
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
u
t
e
 
(
`
w
r
i
t
e
_
s
i
m
`
,
`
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
`
,
 
`
i
n
s
t
a
l
l
`
,
 
`
t
a
k
e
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
 
f
i
r
s
t
 
t
a
k
e
s
 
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
 
b
a
c
k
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
 
t
h
e
 
j
o
b
;
 
i
t
s
 
r
e
s
u
l
t
 
t
h
e
n
 
w
a
i
t
s
 
i
n
 
t
h
e
 
h
o
s
t
.
 
A
 
p
a
n
i
c
 
i
n
 
t
h
e
 
j
o
b
r
e
s
u
m
e
s
 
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
.
A
 
p
l
a
y
e
r
 
c
o
m
m
a
n
d
 
t
h
e
r
e
f
o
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
 
t
i
c
k
 
i
n
 
f
l
i
g
h
t
,
 
a
t
 
m
o
s
t
 
o
n
e
 
t
i
c
k
.
H
e
a
v
y
 
q
u
e
r
i
e
s
 
c
a
n
 
s
t
i
l
l
 
m
o
v
e
 
t
o
 
r
e
q
u
e
s
t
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
f
t
e
r
 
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
f
t
h
a
t
 
w
a
i
t
 
s
h
o
w
s
 
i
n
 
p
l
a
y
.
#
#
#
 
P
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
h
r
e
a
d
`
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
`
 
i
s
 
s
p
l
i
t
 
i
n
t
o
 
t
h
r
e
e
 
p
a
r
t
s
:
-
 
t
h
e
 
p
r
e
p
a
r
e
,
 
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
 
c
l
i
e
n
t
 
r
e
a
d
s
,
 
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
 
a
n
d
 
t
h
e
 
 
d
e
f
e
r
r
e
d
 
e
f
f
e
c
t
s
;
-
 
`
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
`
,
 
w
h
i
c
h
 
b
o
r
r
o
w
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
 
a
p
p
;
-
 
`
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
`
,
 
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
.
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
 
o
n
 
t
h
e
 
d
e
f
e
r
r
e
d
 
p
a
t
h
 
c
a
n
 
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
n
s
t
e
a
d
 
o
f
 
r
u
n
 
i
n
l
i
n
e
.
 
T
h
e
 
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
 
s
w
i
t
c
h
:
 
e
v
e
r
y
 
d
e
s
k
t
o
p
 
b
u
i
l
d
u
s
e
s
 
i
t
 
(
`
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
v
a
i
l
a
b
l
e
`
)
.
 
N
o
 
p
a
s
s
 
w
a
i
t
s
 
f
o
r
 
a
 
l
e
n
t
 
t
i
c
k
(
`
S
i
m
H
o
s
t
:
:
p
a
s
s
_
m
a
y
_
r
u
n
`
)
.
 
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
 
i
t
 
r
u
n
n
i
n
g
 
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
 
a
d
m
i
t
(
`
s
i
m
_
t
i
c
k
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
`
)
:
 
t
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
,
 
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
,
 
a
n
d
 
i
t
 
d
r
a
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
e
 
t
i
c
k
.
 
W
h
e
n
 
t
h
e
 
t
i
c
k
 
e
n
d
s
,
 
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
a
k
e
s
 
t
h
e
e
v
e
n
t
 
l
o
o
p
 
(
`
S
i
m
H
o
s
t
:
:
s
e
t
_
w
a
k
e
`
,
 
a
n
 
`
E
v
e
n
t
L
o
o
p
P
r
o
x
y
`
)
,
 
a
n
d
 
`
a
b
o
u
t
_
t
o
_
w
a
i
t
`
s
e
r
v
i
c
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
 
a
t
 
o
n
c
e
,
 
w
i
t
h
o
u
t
 
a
 
d
r
a
w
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
 
t
i
c
k
 
l
e
a
v
e
s
 
w
i
t
h
o
u
t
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
 
r
e
d
r
a
w
.
 
A
 
p
a
s
s
 
t
h
a
t
 
g
o
e
s
 
o
n
:
1
.
 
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
,
 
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
 
i
n
 
t
h
e
 
p
a
s
s
:
 
r
u
n
 
t
h
e
 
e
n
d
e
d
 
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
 
a
n
d
 
h
a
n
d
 
i
t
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
.
 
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
a
t
 
t
i
c
k
 
i
s
 
d
r
o
p
p
e
d
,
 
a
n
d
 
r
e
a
d
s
 
s
e
e
 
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
 
a
g
a
i
n
;
2
.
 
t
h
e
 
p
a
s
s
'
s
 
o
w
n
 
s
e
r
v
i
c
e
:
 
p
a
u
s
e
 
a
n
d
 
c
h
r
o
n
o
 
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
,
 
s
a
v
e
s
.
 
T
h
e
y
 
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
,
 
a
n
d
 
n
o
t
h
i
n
g
 
i
s
 
i
n
 
f
l
i
g
h
t
;
3
.
 
i
f
 
a
 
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
,
 
t
i
c
k
 
i
t
 
i
n
l
i
n
e
 
o
r
 
l
e
n
d
 
i
t
.
 
L
e
n
d
i
n
g
 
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
 
 
 
w
o
r
l
d
 
a
s
 
i
t
 
i
s
 
n
o
w
,
 
a
n
d
 
t
h
e
 
d
r
a
w
 
r
e
a
d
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
 
r
u
n
s
.
O
n
l
y
 
o
n
e
 
t
i
c
k
 
c
a
n
 
r
u
n
 
b
e
s
i
d
e
 
a
 
d
r
a
w
,
 
a
n
d
 
e
a
c
h
 
l
e
n
t
 
t
i
c
k
 
c
o
s
t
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
f
r
a
m
e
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
 
s
e
r
v
i
c
e
 
i
s
 
l
e
n
t
.
 
`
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
r
u
n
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
 
t
h
a
t
 
i
s
 
d
u
e
 
w
i
t
h
i
n
 
i
t
s
 
c
a
t
c
h
-
u
p
 
b
u
d
g
e
t
 
(
e
i
g
h
t
 
p
a
s
s
e
s
,
e
i
g
h
t
 
m
i
l
l
i
s
e
c
o
n
d
s
)
:
 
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
 
0
,
 
w
h
i
c
h
 
n
e
v
e
r
 
w
a
i
t
s
,
 
t
h
a
t
 
i
s
 
u
p
 
t
o
 
e
i
g
h
t
f
r
a
m
e
s
 
a
 
p
i
c
t
u
r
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
 
w
i
l
l
 
f
o
l
l
o
w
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
:
 
a
n
o
t
h
e
r
 
f
r
a
m
e
 
i
s
 
d
u
e
,
 
a
n
d
 
t
h
e
b
u
d
g
e
t
 
i
s
 
s
t
i
l
l
 
o
p
e
n
 
a
f
t
e
r
 
t
h
i
s
 
o
n
e
'
s
 
e
x
p
e
c
t
e
d
 
t
i
c
k
 
t
i
m
e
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
e
 
t
h
r
e
a
d
,
 
a
n
d
 
p
u
b
l
i
s
h
e
s
 
n
o
t
h
i
n
g
,
 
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
 
(
b
e
l
o
w
)
.
 
T
h
e
 
f
r
a
m
e
 
n
o
t
h
i
n
g
 
f
o
l
l
o
w
s
 
i
s
 
l
e
n
t
,
 
a
n
d
 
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
 
e
n
d
s
 
t
h
e
r
e
:
 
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
 
w
o
u
l
d
 
o
n
l
y
 
f
i
n
d
 
i
t
 
r
u
n
n
i
n
g
;
 
a
 
l
e
n
t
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
 
e
n
d
s
 
i
t
 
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
,
 
a
n
d
 
t
h
e
 
t
i
c
k
'
s
 
e
n
d
 
w
a
k
e
s
 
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
r
u
n
s
 
t
h
e
 
n
e
x
t
 
f
r
a
m
e
 
d
u
e
.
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
'
s
 
e
x
t
r
a
 
f
r
a
m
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
 
r
u
l
e
.
A
 
l
e
n
t
 
t
i
c
k
 
f
r
e
e
s
 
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
 
f
r
o
m
 
t
h
e
 
t
i
c
k
 
a
n
d
 
c
o
s
t
s
 
i
t
 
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
p
y
 
w
h
e
n
 
t
h
e
 
t
i
c
k
 
l
e
a
v
e
s
,
 
a
n
y
 
w
a
i
t
 
f
o
r
 
i
t
,
 
a
n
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
 
d
r
o
p
(
`
S
i
m
H
o
s
t
:
:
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
)
.
 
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
t
i
c
k
 
i
s
 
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
 
l
e
s
s
 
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
 
d
i
d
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
 
a
s
 
w
e
l
l
 
(
`
s
i
m
_
t
i
c
k
:
:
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
)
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
 
s
a
y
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
 
o
n
 
a
 
l
a
r
g
e
m
a
p
 
t
h
e
 
h
a
s
h
 
a
l
o
n
e
 
c
a
n
 
t
a
k
e
 
l
o
n
g
e
r
 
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
 
I
n
 
a
 
1
v
2
9
 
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
 
3
0
-
s
t
a
r
t
 
m
a
p
 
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
 
t
i
c
k
 
u
n
t
i
l
 
t
h
e
 
b
a
t
t
l
e
 
i
s
 
l
a
r
g
e
,
 
s
o
 
l
e
n
d
i
n
g
 
e
v
e
r
y
 
l
a
s
t
 
f
r
a
m
e
 
m
a
d
e
G
a
m
e
S
p
e
e
d
 
0
 
r
u
n
 
8
 
t
o
 
2
2
%
 
s
l
o
w
e
r
 
t
h
e
r
e
,
 
a
n
d
 
f
a
r
 
s
l
o
w
e
r
 
w
h
e
n
 
o
t
h
e
r
 
p
r
o
g
r
a
m
s
k
e
p
t
 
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
r
e
.
B
e
t
w
e
e
n
 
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
 
a
n
d
 
t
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
 
n
o
t
h
i
n
g
 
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
 
a
 
w
r
i
t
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
 
t
i
c
k
,
 
a
n
d
 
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
n
 
d
i
d
 
n
o
t
 
r
u
n
b
e
s
i
d
e
 
t
h
e
 
d
r
a
w
.
 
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
 
E
X
I
T
 
c
h
e
c
k
 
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
o
o
k
s
 
a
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
 
b
e
f
o
r
e
 
i
t
 
t
a
k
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
,
 
a
n
d
 
t
h
e
 
d
r
a
w
-
t
i
m
e
 
r
a
d
a
r
 
d
r
a
i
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
m
a
r
k
s
 
t
o
 
t
h
e
 
t
a
i
l
 
w
h
i
l
e
 
a
 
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
 
`
S
i
m
H
o
s
t
`
 
c
o
u
n
t
s
 
j
o
b
s
 
t
a
k
e
n
 
b
a
c
k
e
a
r
l
y
 
a
n
d
 
l
o
g
s
 
t
h
e
m
 
e
v
e
r
y
 
1
,
0
2
4
 
t
i
c
k
s
 
a
n
d
 
w
h
e
n
 
a
 
s
c
e
n
a
r
i
o
 
l
e
a
v
e
s
.
 
W
i
n
d
o
w
e
v
e
n
t
s
 
w
a
i
t
,
 
i
n
 
o
r
d
e
r
,
 
w
h
i
l
e
 
a
 
t
i
c
k
 
i
s
 
o
u
t
,
 
s
i
n
c
e
 
a
n
 
e
v
e
n
t
 
m
a
y
 
w
r
i
t
e
 
t
h
e
w
o
r
l
d
 
(
`
A
p
p
:
:
r
e
l
e
a
s
e
_
h
e
l
d
_
e
v
e
n
t
s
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
 
t
h
a
t
 
f
i
n
d
s
 
t
h
e
 
t
i
c
k
 
b
a
c
k
 
r
u
n
s
i
t
s
 
t
a
i
l
,
 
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
m
,
 
t
h
e
n
 
s
e
r
v
i
c
e
s
,
 
s
o
 
i
n
p
u
t
 
a
c
t
s
 
a
t
 
m
o
s
t
 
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
r
t
h
a
n
 
i
n
l
i
n
e
.
 
P
o
i
n
t
e
r
 
m
o
t
i
o
n
 
w
i
t
h
 
n
o
t
h
i
n
g
 
h
e
l
d
 
a
h
e
a
d
 
o
f
 
i
t
 
g
o
e
s
 
o
n
,
 
s
o
 
t
h
e
c
u
r
s
o
r
 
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
 
h
a
n
d
;
 
a
 
m
o
t
i
o
n
 
t
h
a
t
 
w
r
i
t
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
.
 
C
o
m
p
o
s
e
d
 
I
M
E
 
t
e
x
t
 
w
a
i
t
s
 
w
i
t
h
 
t
h
e
 
h
e
l
d
 
e
v
e
n
t
s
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
o
v
e
r
t
a
k
e
 
a
 
k
e
y
 
p
r
e
s
s
e
d
 
b
e
f
o
r
e
 
i
t
.
 
C
a
p
t
u
r
e
s
 
a
n
d
 
h
i
d
d
e
n
 
r
u
n
s
 
k
e
e
p
 
t
h
e
 
o
l
d
o
r
d
e
r
:
 
t
h
e
i
r
 
p
a
s
s
 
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
,
 
s
o
 
e
a
c
h
 
p
i
c
t
u
r
e
 
f
o
l
l
o
w
s
 
a
 
f
i
n
i
s
h
e
d
o
n
e
.
W
h
i
l
e
 
a
 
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
,
 
d
r
a
w
i
n
g
 
s
h
o
w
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
e
 
t
i
c
k
 
b
e
h
i
n
d
 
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
 
(
L
A
N
 
o
r
 
o
n
l
i
n
e
)
 
c
a
n
 
b
e
 
l
e
n
t
 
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
 
O
n
 
t
h
e
 
t
h
r
e
a
d
 
i
t
r
u
n
s
 
L
o
g
i
c
 
a
n
d
 
i
t
s
 
c
h
e
c
k
s
u
m
 
a
n
d
 
s
t
o
p
s
 
a
t
 
`
Q
u
e
u
e
_
A
I
`
:
 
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
 
e
x
c
h
a
n
g
e
 
w
i
t
h
 
a
 
w
a
i
t
 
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
 
t
h
e
 
c
h
e
c
k
s
u
m
.
 
F
i
n
i
s
h
i
n
g
 
t
h
e
 
t
i
c
k
a
p
p
l
i
e
s
 
t
h
a
t
 
r
e
c
o
r
d
 
t
o
 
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
,
 
t
h
e
n
 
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
 
w
a
i
t
 
i
s
 
r
e
s
u
m
e
d
 
(
`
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
`
)
:
 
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
 
r
u
n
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
,
 
t
h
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
 
a
n
d
 
t
h
e
 
c
o
m
m
i
t
.
 
T
h
e
s
e
s
s
i
o
n
 
n
e
v
e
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
a
i
n
 
t
h
r
e
a
d
,
 
a
n
d
 
t
h
e
 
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
 
g
a
m
e
m
d
'
s
 
o
r
d
e
r
:
L
o
g
i
c
,
 
c
h
e
c
k
s
u
m
,
 
e
x
c
h
a
n
g
e
,
 
w
a
i
t
,
 
d
i
s
p
a
t
c
h
.
 
A
 
t
i
c
k
 
o
n
 
t
h
e
 
t
h
r
e
a
d
 
t
h
e
r
e
f
o
r
e
n
e
v
e
r
 
e
x
e
c
u
t
e
s
 
d
e
p
a
r
t
u
r
e
s
 
o
r
 
a
n
 
E
X
I
T
.
 
T
w
o
 
m
e
a
s
u
r
e
m
e
n
t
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
a
c
r
o
s
s
 
t
h
e
 
h
a
n
d
-
o
f
f
:
 
`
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
`
 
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
`
Q
u
e
u
e
_
A
I
`
 
o
n
 
t
h
e
 
t
h
r
e
a
d
,
 
a
n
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
 
i
s
 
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
o
n
e
.
O
n
l
i
n
e
,
 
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
 
a
 
f
r
a
m
e
 
i
s
 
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
,
 
a
s
 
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
 
a
s
k
s
 
i
t
,
 
n
o
t
 
o
f
 
t
h
e
l
o
c
a
l
 
t
i
m
e
r
.
T
h
e
s
e
 
f
r
a
m
e
s
 
a
l
w
a
y
s
 
s
t
a
y
 
i
n
l
i
n
e
:
-
 
r
e
p
l
a
y
,
 
a
 
c
a
m
p
a
i
g
n
'
s
 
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
 
(
t
h
e
 
d
e
f
e
r
r
e
d
 
 
p
a
t
h
 
d
o
e
s
 
n
o
t
 
a
p
p
l
y
 
t
o
 
t
h
e
m
)
;
-
 
a
 
n
e
t
w
o
r
k
 
r
e
s
t
o
r
e
,
 
w
h
i
c
h
 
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
;
-
 
r
e
s
u
m
e
d
 
f
r
a
m
e
s
:
 
o
u
t
c
o
m
e
,
 
n
e
t
w
o
r
k
 
a
n
d
 
c
h
e
c
k
s
u
m
 
w
a
i
t
s
;
-
 
`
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
`
 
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
 
a
n
d
 
d
e
b
u
g
 
f
r
a
m
e
 
s
t
e
p
s
,
 
w
h
i
c
h
 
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
.
 
A
 
t
i
c
k
 
a
l
r
e
a
d
y
 
i
n
 
f
l
i
g
h
t
 
f
i
n
i
s
h
e
s
 
b
e
f
o
r
e
 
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
 
i
s
 
 
c
o
u
n
t
e
d
.
A
 
p
a
s
s
 
w
h
o
s
e
 
f
i
n
i
s
h
e
d
 
t
i
c
k
 
l
e
f
t
 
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
,
 
a
 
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
 
p
a
u
s
e
 
o
r
 
a
 
r
e
s
u
l
t
 
t
o
 
r
o
u
t
e
 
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
 
n
o
t
h
i
n
g
:
 
s
t
e
p
 
2
 
s
e
e
s
 
i
t
b
e
f
o
r
e
 
s
t
e
p
 
3
.
T
h
e
 
b
r
o
w
s
e
r
 
l
e
n
d
s
 
t
i
c
k
s
 
o
n
l
y
 
i
n
 
i
t
s
 
m
u
l
t
i
-
t
h
r
e
a
d
e
d
 
p
a
c
k
a
g
e
 
(
b
e
l
o
w
)
.
R
e
s
i
d
u
a
l
s
:
-
 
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
 
t
h
r
e
a
d
 
s
t
i
l
l
 
r
u
n
s
 
o
n
e
 
t
i
c
k
 
p
e
r
 
h
a
n
d
-
o
f
f
:
 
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
 
 
r
u
n
s
 
e
a
c
h
 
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
e
s
 
t
h
e
 
n
e
x
t
.
 
T
h
e
 
w
a
k
e
 
k
e
e
p
s
 
t
h
a
t
 
g
a
p
 
t
o
 
 
t
h
e
 
t
a
i
l
'
s
 
o
w
n
 
c
o
s
t
,
 
n
o
t
 
a
 
p
i
c
t
u
r
e
.
-
 
H
e
l
d
 
w
i
n
d
o
w
 
e
v
e
n
t
s
 
i
n
c
l
u
d
e
 
`
R
e
s
i
z
e
d
`
 
a
n
d
 
`
S
c
a
l
e
F
a
c
t
o
r
C
h
a
n
g
e
d
`
:
 
a
 
w
i
n
d
o
w
 
 
r
e
s
i
z
e
d
 
w
h
i
l
e
 
a
 
t
i
c
k
 
i
s
 
o
u
t
 
r
e
c
o
n
f
i
g
u
r
e
s
 
i
t
s
 
s
u
r
f
a
c
e
 
w
h
e
n
 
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
 
(
`
f
o
l
l
o
w
_
w
i
n
d
o
w
_
s
i
z
e
`
 
c
o
v
e
r
s
 
t
h
e
 
d
r
a
w
s
 
b
e
t
w
e
e
n
)
.
 
W
h
i
l
e
 
e
v
e
n
t
s
 
a
r
e
 
 
h
e
l
d
,
 
t
h
e
 
a
r
r
o
w
 
k
e
y
s
 
q
u
e
u
e
 
n
o
 
s
c
r
o
l
l
,
 
s
i
n
c
e
 
a
 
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
m
 
y
e
t
.
-
 
A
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
 
0
 
t
h
e
 
t
i
c
k
 
r
a
t
e
 
i
s
 
b
o
u
n
d
e
d
 
b
y
 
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
 
b
u
d
g
e
t
,
 
e
i
g
h
t
 
 
f
r
a
m
e
s
 
o
r
 
e
i
g
h
t
 
m
i
l
l
i
s
e
c
o
n
d
s
 
a
 
p
i
c
t
u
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
 
t
h
e
 
t
h
r
e
a
d
.
 
R
u
n
n
i
n
g
 
 
t
h
o
s
e
 
f
r
a
m
e
s
 
b
a
c
k
 
t
o
 
b
a
c
k
 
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
 
n
e
e
d
s
 
e
a
c
h
 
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
 
i
n
p
u
t
s
 
a
n
d
 
i
t
s
 
t
a
i
l
 
t
o
 
l
e
a
v
e
 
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
'
s
 
p
a
s
s
.
-
 
A
t
 
2
0
,
0
0
0
 
u
n
i
t
s
 
a
n
d
 
3
0
 
h
o
u
s
e
s
 
(
`
s
i
m
-
b
e
n
c
h
 
-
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
a
r
c
h
 
 
-
-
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
f
r
a
m
e
`
)
,
 
k
e
e
p
i
n
g
 
a
 
f
r
a
m
e
 
e
a
c
h
 
t
i
c
k
 
t
a
k
e
s
 
t
h
e
 
m
e
a
n
 
t
i
c
k
 
f
r
o
m
 
 
5
4
.
0
 
m
s
 
t
o
 
6
4
.
6
 
m
s
;
 
t
h
e
 
f
i
n
a
l
 
h
a
s
h
 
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
 
A
 
l
e
n
t
 
t
i
c
k
 
t
h
e
r
e
f
o
r
e
 
 
g
a
i
n
s
 
o
n
l
y
 
w
h
e
r
e
 
t
h
e
 
d
r
a
w
 
i
t
 
r
u
n
s
 
b
e
s
i
d
e
 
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
 
i
t
s
 
f
r
a
m
e
.
-
 
A
 
t
i
c
k
 
w
h
o
s
e
 
t
a
i
l
 
h
a
s
 
n
o
t
 
r
u
n
 
w
h
e
n
 
a
 
d
e
b
u
g
 
t
o
o
l
 
o
r
 
a
 
l
o
a
d
 
t
a
k
e
s
 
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
 
b
a
c
k
 
k
e
e
p
s
 
i
t
s
 
r
e
s
u
l
t
 
u
n
t
i
l
 
t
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
,
 
o
r
 
d
r
o
p
s
 
i
t
 
w
h
e
n
 
a
 
 
s
c
e
n
a
r
i
o
 
i
s
 
i
n
s
t
a
l
l
e
d
.
#
#
#
 
T
h
e
 
b
r
o
w
s
e
r
T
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
s
 
h
a
v
e
 
n
o
 
t
h
r
e
a
d
s
 
a
n
d
 
t
i
c
k
 
i
n
l
i
n
e
.
 
T
h
e
m
u
l
t
i
-
t
h
r
e
a
d
e
d
 
p
a
c
k
a
g
e
 
(
`
t
o
o
l
s
/
w
a
s
m
/
b
u
i
l
d
.
p
y
 
-
-
t
h
r
e
a
d
s
`
,
[
W
a
s
m
 
g
u
i
d
e
]
(
w
a
s
m
.
m
d
#
m
u
l
t
i
-
t
h
r
e
a
d
e
d
-
b
u
i
l
d
-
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
)
)
 
l
e
n
d
s
 
t
i
c
k
s
 
a
s
d
e
s
k
t
o
p
 
d
o
e
s
,
 
b
u
t
 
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
 
t
r
a
p
s
 
w
h
e
n
e
v
e
r
 
i
t
 
w
a
i
t
s
 
f
o
r
a
n
o
t
h
e
r
 
t
h
r
e
a
d
,
 
s
o
 
t
w
o
 
t
h
i
n
g
s
 
d
i
f
f
e
r
:
-
 
*
*
T
h
e
 
t
h
r
e
a
d
 
i
s
 
a
 
W
e
b
 
W
o
r
k
e
r
*
*
 
(
`
w
e
b
:
:
s
i
m
_
w
o
r
k
e
r
`
)
:
 
a
 
m
o
d
u
l
e
 
w
o
r
k
e
r
 
t
h
a
t
 
 
s
h
a
r
e
s
 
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
 
m
e
m
o
r
y
,
 
s
t
a
r
t
e
d
 
t
h
e
 
w
a
y
 
w
a
s
m
-
b
i
n
d
g
e
n
-
r
a
y
o
n
 
s
t
a
r
t
s
 
t
h
e
 
 
p
o
o
l
'
s
 
w
o
r
k
e
r
s
 
b
u
t
 
w
i
t
h
 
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
'
s
 
8
 
M
i
B
 
s
t
a
c
k
.
 
T
h
e
 
p
o
o
l
'
s
 
w
o
r
k
e
r
s
 
 
g
e
t
 
w
a
s
m
-
b
i
n
d
g
e
n
'
s
 
2
 
M
i
B
,
 
a
n
d
 
a
 
W
a
s
m
 
s
t
a
c
k
 
t
h
a
t
 
o
v
e
r
f
l
o
w
s
 
w
r
i
t
e
s
 
o
v
e
r
 
t
h
e
 
 
h
e
a
p
.
 
T
h
e
 
f
i
r
s
t
 
p
a
s
s
 
o
f
 
a
 
s
c
e
n
a
r
i
o
 
s
t
a
r
t
s
 
i
t
,
 
a
n
d
 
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
 
p
a
g
e
 
i
s
 
 
c
r
o
s
s
-
o
r
i
g
i
n
 
i
s
o
l
a
t
e
d
 
a
n
d
 
`
i
n
i
t
T
h
r
e
a
d
P
o
o
l
`
 
s
t
a
r
t
e
d
 
t
h
e
 
p
o
o
l
:
 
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
o
o
l
,
 
r
a
y
o
n
 
r
u
n
s
 
i
t
s
 
w
o
r
k
 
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
k
e
r
'
s
 
p
a
r
a
l
l
e
l
 
 
w
o
r
k
 
w
o
u
l
d
 
w
a
i
t
 
f
o
r
 
i
n
 
v
a
i
n
.
 
U
n
t
i
l
 
t
h
e
 
w
o
r
k
e
r
 
r
u
n
s
,
 
f
r
a
m
e
s
 
t
i
c
k
 
i
n
l
i
n
e
.
 
 
I
t
 
i
s
 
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
 
a
n
d
 
o
f
f
 
u
n
l
e
s
s
 
t
h
e
 
p
a
g
e
 
t
u
r
n
s
 
i
t
 
o
n
:
 
 
`
s
e
t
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
`
 
t
a
k
e
s
 
`
1
`
 
t
o
 
t
u
r
n
 
i
t
 
o
n
,
 
`
a
l
w
a
y
s
`
 
t
o
 
l
e
n
d
 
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
 
i
t
 
c
a
n
 
t
a
k
e
,
 
o
r
 
`
0
`
.
 
L
e
n
d
i
n
g
 
t
h
e
n
 
f
o
l
l
o
w
s
 
d
e
s
k
t
o
p
'
s
 
r
u
l
e
s
.
-
 
*
*
N
o
t
h
i
n
g
 
w
a
k
e
s
 
t
h
e
 
l
o
o
p
.
*
*
 
T
h
e
 
n
e
x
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
 
f
r
a
m
e
 
a
s
k
s
 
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
i
c
k
 
h
a
s
 
e
n
d
e
d
.
 
E
v
e
r
y
 
w
i
n
d
o
w
 
e
v
e
n
t
 
w
a
i
t
s
 
w
h
i
l
e
 
a
 
t
i
c
k
 
i
s
 
o
u
t
,
 
p
o
i
n
t
e
r
 
 
m
o
t
i
o
n
 
t
o
o
,
 
a
n
d
 
a
 
w
r
i
t
e
 
n
o
 
r
o
u
t
e
 
c
o
v
e
r
s
 
(
a
 
d
e
b
u
g
 
t
o
o
l
,
 
a
 
t
e
a
r
d
o
w
n
)
 
s
p
i
n
s
 
 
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
 
e
n
d
s
 
a
n
d
 
c
o
u
n
t
s
 
a
s
 
a
n
 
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
.
 
T
h
e
 
o
t
h
e
r
 
r
o
u
t
e
s
 
l
e
a
v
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
 
a
l
o
n
e
:
 
d
e
p
a
r
t
u
r
e
s
,
 
t
h
e
 
E
X
I
T
 
c
h
e
c
k
 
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
 
d
r
a
i
n
,
 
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
 
f
r
a
m
e
s
 
h
a
n
d
 
Q
u
e
u
e
_
A
I
 
b
a
c
k
 
t
o
 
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
,
 
s
o
 
t
h
e
 
W
e
b
S
o
c
k
e
t
 
 
s
e
s
s
i
o
n
 
n
e
v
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
.
N
o
t
h
i
n
g
 
t
h
e
 
d
r
a
w
 
a
n
d
 
a
 
t
i
c
k
 
c
a
n
 
b
o
t
h
 
t
a
k
e
 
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
(
`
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
`
)
.
 
T
h
e
 
z
o
n
e
 
g
r
i
d
'
s
 
p
r
e
c
h
e
c
k
 
m
e
m
o
,
 
a
n
d
 
t
h
e
 
a
p
p
'
s
 
M
a
i
n
 
R
N
G
 
c
e
l
l
,
l
o
c
k
 
w
i
t
h
 
`
w
a
s
m
_
s
y
n
c
`
'
s
 
m
u
t
e
x
,
 
w
h
i
c
h
 
s
p
i
n
s
 
t
h
e
r
e
.
 
O
n
c
e
-
c
e
l
l
s
 
b
o
t
h
 
c
a
n
 
r
e
a
c
h
 
(
t
h
e
s
t
a
t
i
c
 
t
a
b
l
e
s
,
 
s
u
c
h
 
a
s
 
`
a
d
j
u
s
t
_
f
o
r
_
z
_
s
t
a
n
d
a
r
d
`
'
s
)
 
n
e
v
e
r
 
w
a
i
t
:
 
t
w
o
 
t
h
r
e
a
d
s
t
h
a
t
 
f
i
l
l
 
o
n
e
 
a
t
 
o
n
c
e
 
b
o
t
h
 
c
o
m
p
u
t
e
 
i
t
,
 
a
n
d
 
o
n
e
 
v
a
l
u
e
 
i
s
 
k
e
p
t
.
 
(
`
w
a
s
m
_
s
y
n
c
`
'
s
 
o
w
n
o
n
c
e
-
c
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
 
s
t
a
n
d
a
r
d
 
l
i
b
r
a
r
y
'
s
 
p
r
i
v
a
t
e
 
s
t
a
t
e
 
a
n
d
 
s
p
i
n
s
 
f
o
r
e
v
e
r
 
o
n
t
h
e
 
n
i
g
h
t
l
y
 
t
h
e
 
b
u
i
l
d
 
u
s
e
s
.
)
 
T
h
e
 
h
o
s
t
 
a
n
d
 
t
h
e
 
w
o
r
k
e
r
 
h
a
n
d
 
e
a
c
h
 
o
t
h
e
r
 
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
 
t
h
r
o
u
g
h
 
a
 
o
n
e
-
s
l
o
t
 
m
a
i
l
b
o
x
 
o
n
 
t
h
e
 
s
a
m
e
 
m
u
t
e
x
,
 
s
i
n
c
e
 
a
 
s
t
a
n
d
a
r
d
c
h
a
n
n
e
l
'
s
 
s
e
n
d
e
r
 
c
a
n
 
w
a
i
t
 
o
n
 
a
 
l
o
c
k
 
o
f
 
i
t
s
 
o
w
n
.
 
A
 
p
a
n
i
c
 
a
b
o
r
t
s
 
a
 
W
a
s
m
w
o
r
k
e
r
,
 
s
o
 
i
t
s
 
t
i
c
k
 
n
e
v
e
r
 
c
o
m
e
s
 
b
a
c
k
:
 
t
h
e
 
p
a
n
i
c
 
h
o
o
k
 
k
e
e
p
s
 
t
h
e
 
m
e
s
s
a
g
e
,
 
a
n
d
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
 
i
t
 
a
t
 
i
t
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
 
w
h
i
c
h
 
r
e
p
o
r
t
s
`
e
n
g
i
n
e
-
e
r
r
o
r
`
 
t
o
 
t
h
e
 
h
o
s
t
.
 
A
 
t
r
a
p
 
t
h
e
 
h
o
o
k
 
n
e
v
e
r
 
s
e
e
s
,
 
s
u
c
h
 
a
s
 
a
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
 
f
a
i
l
u
r
e
,
 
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
 
s
a
m
e
 
p
l
a
c
e
 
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
 
w
o
r
k
e
r
'
s
 
s
c
r
i
p
t
.
Every way the worker can stop reaches the main thread the same way: a
worker that cannot fetch its script, cannot start, or cannot import the
engine reports itself, and the first failure is kept. A tick that was on
the worker never comes back, so the game ends there and the host gets
`engine-error`; a worker that stopped with no tick out leaves the game on
the main thread, lends it nothing more, and the host gets
`worker-stopped`. The message the player sees says what happened and what
to do and names no internal detail; the worker's own report stays in the
log. The worker's script writes the failure into the memory both threads
share, because a main thread that is spinning for a lent tick cannot run
the JavaScript that would report it.
R
e
s
i
d
u
a
l
s
:
-
 
W
h
i
l
e
 
t
h
e
 
p
o
o
l
 
r
u
n
s
 
a
 
t
i
c
k
'
s
 
p
a
r
a
l
l
e
l
 
w
o
r
k
,
 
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
 
w
o
r
k
e
r
 
w
a
i
t
s
 
 
f
o
r
 
i
t
,
 
a
s
 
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
 
d
i
d
,
 
i
n
s
t
e
a
d
 
o
f
 
j
o
i
n
i
n
g
 
i
n
.
 
T
h
e
 
p
o
o
l
 
k
e
e
p
s
 
o
n
e
 
 
w
o
r
k
e
r
 
p
e
r
 
C
P
U
 
t
h
r
e
a
d
 
b
u
t
 
t
h
e
 
m
a
i
n
 
o
n
e
.
-
 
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
 
t
h
e
 
t
i
c
k
 
r
u
n
n
i
n
g
 
p
u
m
p
s
 
n
o
 
a
u
d
i
o
 
a
n
d
 
s
e
r
v
i
c
e
s
 
n
o
 
n
e
t
w
o
r
k
 
 
u
n
t
i
l
 
t
h
e
 
n
e
x
t
 
o
n
e
,
 
a
t
 
m
o
s
t
 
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
r
.
 
O
n
 
d
e
s
k
t
o
p
 
t
h
e
 
t
i
c
k
'
s
 
w
a
k
e
 
 
b
r
i
n
g
s
 
t
h
a
t
 
p
a
s
s
 
a
t
 
o
n
c
e
.
-
 
A
 
p
o
o
l
 
w
o
r
k
e
r
'
s
 
p
a
n
i
c
 
d
u
r
i
n
g
 
a
n
 
i
n
l
i
n
e
 
t
i
c
k
 
s
t
i
l
l
 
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
 
t
h
r
e
a
d
 
 
s
p
i
n
n
i
n
g
 
i
n
 
r
a
y
o
n
,
 
s
o
 
t
h
e
 
t
a
b
 
f
r
e
e
z
e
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
 
r
e
p
o
r
t
i
n
g
 
i
t
.
- A worker that is killed without running its script (the browser ends it)
  writes nothing into the shared memory, so a main thread spinning for that
  worker's tick keeps spinning. The script's own failure path covers the
  traps and the panics.
#
#
 
S
t
a
t
u
s
 
(
r
e
n
d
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
,
 
p
h
a
s
e
s
 
2
–
3
)
D
o
n
e
:
 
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
 
t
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
 
f
r
a
m
e
 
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
 
o
n
l
y
;
 
t
h
e
w
o
r
l
d
 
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
 
t
i
c
k
s
 
s
h
a
r
e
s
 
n
o
 
s
t
o
r
a
g
e
 
w
i
t
h
 
t
h
e
m
 
(
t
h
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
`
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
`
 
a
s
i
d
e
)
.
 
E
n
t
i
t
i
e
s
,
 
t
h
e
 
z
o
n
e
 
g
r
i
d
,
 
f
o
g
 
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
e
a
m
 
s
c
r
i
p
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
 
a
r
e
 
n
o
 
l
o
n
g
e
r
 
c
o
p
y
-
o
n
-
w
r
i
t
e
.
 
T
h
e
 
a
p
p
 
a
n
d
 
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
 
d
r
a
w
s
e
p
a
r
a
t
e
 
M
a
i
n
 
R
N
G
 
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
N
o
t
 
d
o
n
e
:
-
 
*
*
S
n
a
p
s
h
o
t
 
c
o
s
t
.
*
*
 
T
h
e
 
g
o
a
l
 
i
s
 
2
 
m
s
 
p
e
r
 
t
i
c
k
 
a
t
 
2
0
,
0
0
0
 
o
b
j
e
c
t
s
.
 
M
e
a
s
u
r
e
d
 
 
i
n
 
a
 
r
e
l
e
a
s
e
 
b
u
i
l
d
 
o
n
 
s
i
m
-
b
e
n
c
h
'
s
 
2
0
,
0
0
0
-
u
n
i
t
,
 
3
0
-
h
o
u
s
e
 
m
a
r
c
h
,
 
o
n
 
a
 
 
1
2
-
c
o
r
e
 
m
a
c
h
i
n
e
 
o
t
h
e
r
 
b
u
i
l
d
s
 
k
e
p
t
 
a
t
 
a
 
l
o
a
d
 
o
f
 
3
0
–
4
0
,
 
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
'
s
 
 
p
a
r
t
 
p
e
r
 
l
e
n
t
 
t
i
c
k
:
 
c
a
p
t
u
r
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
 
5
.
0
–
5
.
6
 
m
s
 
(
r
e
c
o
r
d
s
 
a
n
d
 
s
c
e
n
e
 
 
f
r
a
m
e
 
s
i
d
e
 
b
y
 
s
i
d
e
)
,
 
s
y
n
c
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
 
c
o
p
y
 
3
.
5
–
3
.
8
 
m
s
,
 
f
r
e
e
i
n
g
 
t
h
e
 
o
l
d
 
 
f
r
a
m
e
 
0
 
m
s
 
(
1
.
6
–
1
.
9
 
m
s
 
o
f
 
p
o
o
l
 
w
o
r
k
)
,
 
8
.
5
–
9
.
4
 
m
s
 
i
n
 
a
l
l
.
 
T
h
e
 
c
o
d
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
s
e
 
c
h
a
n
g
e
s
,
 
r
u
n
 
b
e
s
i
d
e
 
i
t
:
 
9
.
3
–
1
0
.
6
 
+
 
2
.
7
–
3
.
0
 
m
s
 
c
a
p
t
u
r
e
,
 
6
.
4
–
7
.
4
 
m
s
 
 
c
o
p
y
,
 
3
.
4
–
3
.
5
 
m
s
 
f
r
e
e
i
n
g
,
 
2
1
.
8
–
2
4
.
5
 
m
s
 
i
n
 
a
l
l
.
 
A
 
r
e
c
o
r
d
 
i
s
 
1
,
1
0
4
 
b
y
t
e
s
.
 
 
T
h
e
 
r
e
c
o
r
d
s
 
a
r
e
 
b
o
u
n
d
 
b
y
 
r
e
a
d
i
n
g
 
2
0
,
0
0
0
 
o
b
j
e
c
t
s
 
s
c
a
t
t
e
r
e
d
 
i
n
 
m
e
m
o
r
y
:
 
e
a
c
h
  touches several cache lines of its `GameEntity`. Left: answer placement,
  lighting and the status strip only for objects near the screen (radar
  facts stay for every object).
-
 
*
*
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
 
t
h
r
e
a
d
 
t
i
c
k
i
n
g
 
o
n
 
i
t
s
 
o
w
n
*
*
,
 
s
e
v
e
r
a
l
 
t
i
c
k
s
 
p
e
r
 
h
a
n
d
-
o
f
f
 
 
(
P
h
a
s
e
 
4
'
s
 
f
i
r
s
t
 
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
 
i
s
 
t
h
e
 
n
e
x
t
 
p
h
a
s
e
.
#
#
 
V
a
l
i
d
a
t
i
o
n
-
 
`
s
i
m
-
b
e
n
c
h
 
-
-
f
r
a
m
e
-
h
a
s
h
e
s
`
 
s
t
a
y
s
 
i
d
e
n
t
i
c
a
l
 
b
e
f
o
r
e
 
a
n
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
 
p
h
a
s
e
:
 
 
1
v
2
9
 
o
n
 
t
h
e
 
3
0
-
s
t
a
r
t
 
m
a
p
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
 
`
x
m
p
3
4
u
4
.
m
a
p
`
 
f
o
r
 
b
r
i
d
g
e
s
.
-
 
R
e
p
l
a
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
m
 
t
e
s
t
s
 
p
a
s
s
.
-
 
B
r
o
w
s
e
r
 
(
m
u
l
t
i
-
t
h
r
e
a
d
e
d
 
p
a
c
k
a
g
e
)
:
 
a
n
 
o
f
f
l
i
n
e
 
1
v
2
9
 
s
k
i
r
m
i
s
h
 
w
i
t
h
 
 
`
s
e
t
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
"
a
l
w
a
y
s
"
)
`
 
t
a
k
e
s
 
n
o
 
t
i
c
k
 
b
a
c
k
 
e
a
r
l
y
 
a
n
d
 
a
c
c
e
p
t
s
 
 
i
n
p
u
t
,
 
a
n
d
 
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
w
n
/
r
u
n
.
s
h
 
b
r
o
w
s
e
r
`
 
w
i
t
h
 
`
S
I
M
_
T
H
R
E
A
D
=
a
l
w
a
y
s
,
0
`
 
a
n
d
 
 
`
a
l
w
a
y
s
`
 
e
n
d
s
 
w
i
t
h
o
u
t
 
a
 
d
e
s
y
n
c
.
-
 
B
e
f
o
r
e
 
p
h
a
s
e
 
2
,
 
m
e
a
s
u
r
e
 
c
l
i
e
n
t
 
d
r
a
w
 
C
P
U
 
a
t
 
2
,
0
0
0
 
u
n
i
t
s
.
 
I
f
 
d
r
a
w
i
n
g
 
a
l
o
n
e
 
 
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
 
f
r
a
m
e
 
b
u
d
g
e
t
,
 
i
t
 
n
e
e
d
s
 
i
t
s
 
o
w
n
 
w
o
r
k
.