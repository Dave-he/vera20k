#
 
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
 
b
e
h
a
v
i
o
r
 
a
n
d
 
o
w
n
e
r
s
h
i
p
W
i
n
d
o
w
s
,
 
m
a
c
O
S
 
a
n
d
 
L
i
n
u
x
 
b
u
i
l
d
s
 
p
r
o
v
i
d
e
 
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
 
n
o
r
m
a
l
 
g
a
m
e
 
m
e
n
u
s
;
 
A
n
d
r
o
i
d
 
b
u
i
l
d
s
 
p
l
a
y
 
L
A
N
 
(
[
A
n
d
r
o
i
d
]
(
a
n
d
r
o
i
d
.
m
d
#
l
a
n
-
p
l
a
y
-
o
n
-
a
n
d
r
o
i
d
)
)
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
 
n
e
t
w
o
r
k
 
p
a
c
k
a
g
e
 
p
l
a
y
s
 
o
n
l
i
n
e
 
a
n
d
,
 
b
u
i
l
t
 
w
i
t
h
 
`
-
-
l
a
n
`
,
 
L
A
N
 
w
i
t
h
 
o
t
h
e
r
b
r
o
w
s
e
r
s
 
o
n
l
y
 
(
[
b
r
o
w
s
e
r
 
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
]
(
w
a
s
m
-
n
e
t
.
e
n
.
m
d
#
l
a
n
-
w
a
s
m
-
l
a
n
)
)
.
B
o
t
h
 
p
a
t
h
s
 
u
s
e
 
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
o
w
n
e
r
s
 
f
o
r
 
s
e
s
s
i
o
n
 
s
e
t
u
p
,
 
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
s
,
 
r
e
l
i
a
b
l
e
 
U
D
P
 
d
e
l
i
v
e
r
y
,
 
f
r
a
m
e
p
a
c
i
n
g
,
 
c
h
e
c
k
s
u
m
s
,
 
d
i
s
c
o
n
n
e
c
t
s
,
 
r
e
s
u
l
t
s
 
a
n
d
 
r
e
m
a
t
c
h
e
s
.
L
e
g
a
c
y
 
I
P
X
 
s
o
c
k
e
t
s
 
a
n
d
 
t
h
e
 
I
P
X
 
p
r
o
t
o
c
o
l
 
a
r
e
 
e
x
c
l
u
d
e
d
.
 
S
h
a
r
e
d
 
b
e
h
a
v
i
o
r
 
i
n
I
P
X
-
n
a
m
e
d
 
c
l
a
s
s
e
s
 
r
e
m
a
i
n
s
 
r
e
l
e
v
a
n
t
.
 
R
e
t
a
i
l
'
s
 
N
e
t
w
o
r
k
 
m
e
n
u
 
c
o
n
s
t
r
u
c
t
s
 
t
h
e
 
I
P
X
i
n
t
e
r
f
a
c
e
 
(
`
5
2
E
3
D
2
`
)
;
 
V
E
R
A
 
u
s
e
s
 
I
P
v
4
 
U
D
P
 
f
o
r
 
t
h
i
s
 
L
A
N
 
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
.
 
T
h
a
t
 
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
 
l
i
m
i
t
e
d
 
b
r
o
a
d
c
a
s
t
 
o
n
 
p
o
r
t
 
1
2
3
4
,
 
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
d
a
p
t
a
t
i
o
n
.
O
n
l
i
n
e
 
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
 
C
l
o
u
d
f
l
a
r
e
 
H
T
T
P
S
 
l
o
b
b
y
 
a
n
d
 
a
u
t
h
e
n
t
i
c
a
t
e
d
 
U
D
P
 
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
l
a
y
s
;
t
h
e
 
l
o
b
b
y
 
g
i
v
e
s
 
e
a
c
h
 
m
a
t
c
h
 
a
 
r
e
l
a
y
 
n
e
a
r
 
i
t
s
 
p
l
a
y
e
r
s
,
 
o
r
 
s
p
r
e
a
d
s
 
i
t
 
o
v
e
r
 
s
e
v
e
r
a
l
r
e
l
a
y
s
 
w
h
e
n
 
t
h
e
y
 
a
r
e
 
f
a
r
 
a
p
a
r
t
.
 
R
e
l
a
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
 
h
a
n
d
l
e
s
 
c
l
i
e
n
t
 
s
o
u
r
c
e
-
a
d
d
r
e
s
s
 
c
h
a
n
g
e
s
;
t
h
e
 
r
e
l
a
y
 
o
r
d
e
r
s
 
m
o
d
e
r
n
 
o
n
l
i
n
e
 
c
o
m
m
a
n
d
s
 
w
h
i
l
e
 
c
l
i
e
n
t
s
 
r
e
t
a
i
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
 
M
a
t
c
h
e
s
 
a
r
e
 
b
e
t
w
e
e
n
V
E
R
A
2
0
k
 
c
l
i
e
n
t
s
;
 
l
e
g
a
c
y
 
I
P
X
 
a
n
d
 
g
a
m
e
m
d
 
w
i
r
e
 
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
 
a
r
e
 
n
o
t
 
s
u
p
p
o
r
t
e
d
.
#
#
 
C
u
r
r
e
n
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
 
p
a
t
h
T
h
e
 
N
e
t
w
o
r
k
 
m
e
n
u
 
e
n
t
e
r
s
 
t
h
e
 
L
A
N
 
l
o
b
b
y
.
 
T
h
e
 
p
h
y
s
i
c
a
l
 
s
e
r
v
i
c
e
 
h
a
n
d
l
e
s
 
d
i
s
c
o
v
e
r
y
,
j
o
i
n
,
 
o
p
t
i
o
n
s
,
 
r
o
s
t
e
r
,
 
r
e
a
d
i
n
e
s
s
 
a
n
d
 
G
O
,
 
t
h
e
n
 
t
r
a
n
s
f
e
r
s
 
t
h
e
 
s
a
m
e
 
s
o
c
k
e
t
 
p
a
i
r
 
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
 
m
a
t
c
h
.
 
F
o
r
 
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
,
 
c
h
o
o
s
e
 
I
n
t
e
r
n
e
t
,
 
t
h
e
n
 
P
l
a
y
 
a
s
 
G
u
e
s
t
,
 
w
h
i
c
h
p
l
a
y
s
 
u
n
d
e
r
 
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
 
`
G
u
e
s
t
N
N
N
N
N
`
 
n
a
m
e
 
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
c
c
o
u
n
t
,
 
o
r
 
S
i
g
n
 
I
n
 
a
n
d
 
P
l
a
y
,
w
h
i
c
h
 
o
p
e
n
s
 
t
h
e
 
a
c
c
o
u
n
t
 
p
a
g
e
:
 
s
i
g
n
 
i
n
 
t
h
e
r
e
,
 
o
r
 
c
r
e
a
t
e
 
a
n
 
a
c
c
o
u
n
t
,
 
r
e
s
e
t
 
i
t
s
p
a
s
s
w
o
r
d
 
o
r
 
d
e
l
e
t
e
 
i
t
 
(
[
A
c
c
o
u
n
t
s
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
#
a
c
c
o
u
n
t
s
)
)
.
 
P
l
a
y
e
r
s
 
t
h
e
n
 
c
r
e
a
t
e
o
r
 
j
o
i
n
 
a
 
g
a
m
e
.
 
A
 
h
o
s
t
 
c
a
n
 
s
e
l
e
c
t
 
E
a
s
y
,
 
N
o
r
m
a
l
 
o
r
 
H
a
r
d
 
A
I
 
f
r
o
m
 
a
n
 
o
p
e
n
 
p
l
a
y
e
r
 
s
l
o
t
 
i
n
B
a
t
t
l
e
 
o
r
 
F
r
e
e
 
F
o
r
 
A
l
l
.
T
h
e
 
H
T
T
P
S
 
s
e
r
v
i
c
e
 
s
u
p
p
l
i
e
s
 
m
a
t
c
h
-
s
p
e
c
i
f
i
c
 
r
e
l
a
y
 
c
r
e
d
e
n
t
i
a
l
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
 
s
a
m
e
 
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
 
c
o
m
m
a
n
d
 
h
a
n
d
o
f
f
.
 
B
o
t
h
 
p
a
t
h
s
 
t
r
a
n
s
f
e
r
 
s
e
l
e
c
t
e
d
 
a
u
t
h
o
r
e
d
 
m
a
p
s
 
o
r
 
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
e
e
d
/
p
r
e
v
i
e
w
 
d
a
t
a
 
a
n
d
 
v
e
r
i
f
y
 
b
u
i
l
d
,
 
r
u
l
e
s
 
a
n
d
 
e
f
f
e
c
t
i
v
e
-
m
a
p
 
a
g
r
e
e
m
e
n
t
 
b
e
f
o
r
e
 
s
t
a
r
t
.
A
 
s
l
o
w
 
m
a
p
 
u
p
l
o
a
d
 
o
r
 
d
o
w
n
l
o
a
d
 
c
a
n
 
s
t
a
y
 
i
n
 
f
l
i
g
h
t
 
w
h
i
l
e
 
a
 
h
o
s
t
 
c
h
a
n
g
e
s
 
s
e
t
t
i
n
g
s
a
n
d
 
g
u
e
s
t
s
 
r
e
c
e
i
v
e
 
r
o
o
m
 
e
v
e
n
t
s
.
 
C
h
a
n
g
i
n
g
 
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
 
m
a
p
 
d
i
s
c
a
r
d
s
 
i
t
s
 
q
u
e
u
e
d
w
o
r
k
.
 
D
e
s
k
t
o
p
 
g
a
m
e
s
 
u
s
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
 
t
h
r
e
a
d
 
t
o
 
v
e
r
i
f
y
 
u
p
l
o
a
d
 
b
y
t
e
s
,
 
r
e
a
d
 
t
h
e
 
m
a
p
c
a
c
h
e
 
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
 
d
o
w
n
l
o
a
d
e
d
 
f
i
l
e
s
.
 
B
r
o
w
s
e
r
 
g
a
m
e
s
 
c
a
n
 
p
o
l
l
 
t
h
e
 
r
o
o
m
 
d
u
r
i
n
g
 
a
 
m
a
p
f
e
t
c
h
.
 
L
o
c
a
l
 
f
i
l
e
 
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
 
s
h
a
r
e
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
 
t
h
r
e
a
d
.
 
B
o
t
h
 
a
p
p
l
y
 
u
p
l
o
a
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
m
e
n
t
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
 
c
u
r
r
e
n
t
 
e
v
e
n
t
 
c
u
r
s
o
r
.
T
h
e
 
m
a
p
 
a
n
d
 
l
o
b
b
y
 
m
e
s
s
a
g
e
s
 
a
r
e
 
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
 
O
l
d
e
r
 
c
l
i
e
n
t
s
 
i
n
 
a
 
c
o
m
p
a
t
i
b
l
e
 
r
o
o
m
,
 
o
r
a
 
c
l
i
e
n
t
 
r
o
l
l
b
a
c
k
,
 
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
r
e
v
i
o
u
s
 
s
c
h
e
d
u
l
i
n
g
 
a
n
d
 
c
a
n
 
p
a
u
s
e
 
o
n
 
a
 
s
l
o
w
 
c
h
u
n
k
.
A
 
r
o
o
m
'
s
 
m
a
p
 
n
a
m
e
 
i
s
 
a
 
l
o
g
i
c
a
l
 
n
a
m
e
 
(
`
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
i
s
_
l
o
g
i
c
a
l
_
n
a
m
e
`
)
:
 
a
 
g
a
m
e
 
r
e
f
u
s
e
s
 
o
n
e
w
i
t
h
 
a
 
d
r
i
v
e
,
 
a
 
r
o
o
t
,
 
a
 
`
.
`
 
o
r
 
`
.
.
`
 
p
a
r
t
,
 
o
r
 
a
 
p
a
r
t
 
W
i
n
d
o
w
s
 
r
e
a
d
s
 
a
s
 
a
 
d
e
v
i
c
e
,
 
s
u
c
h
 
a
s
`
C
O
N
`
 
o
r
 
`
C
O
M
1
`
.
 
R
e
f
u
s
i
n
g
 
t
h
e
 
d
e
v
i
c
e
 
p
a
r
t
 
c
h
a
n
g
e
s
 
n
o
 
p
a
c
k
e
t
s
:
 
a
n
 
o
l
d
e
r
 
b
u
i
l
d
 
s
t
i
l
l
 
a
d
m
i
t
s
s
u
c
h
 
a
 
n
a
m
e
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
a
d
m
i
t
s
 
i
t
 
a
g
a
i
n
.
G
a
m
e
s
 
w
i
t
h
 
t
w
o
 
o
r
 
m
o
r
e
 
h
u
m
a
n
 
p
l
a
y
e
r
s
 
n
u
m
b
e
r
 
t
h
e
i
r
 
o
b
j
e
c
t
s
 
f
r
o
m
 
o
n
e
 
a
g
r
e
e
d
 
s
t
a
r
t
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
 
w
h
o
s
e
 
g
a
m
e
 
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
 
t
h
e
 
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
 
d
i
a
l
o
g
 
o
r
 
a
n
 
e
a
r
l
i
e
r
 
m
a
t
c
h
 
n
u
m
b
e
r
s
t
h
e
m
 
a
s
 
o
n
e
 
j
u
s
t
 
o
p
e
n
e
d
 
d
o
e
s
;
 
n
o
t
h
i
n
g
 
n
e
w
 
i
s
 
e
x
c
h
a
n
g
e
d
,
 
a
n
d
 
o
l
d
e
r
 
b
u
i
l
d
s
 
a
r
e
r
e
f
u
s
e
d
 
b
y
 
t
h
e
 
[
b
u
i
l
d
 
c
h
e
c
k
]
(
#
b
u
i
l
d
-
c
h
e
c
k
)
.
F
r
e
s
h
 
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
 
m
a
t
c
h
e
s
 
a
l
s
o
 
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
 
l
o
c
a
l
 
t
r
i
g
g
e
r
 
v
a
r
i
a
b
l
e
s
 
f
r
o
m
 
t
h
e
i
n
c
o
m
i
n
g
 
m
a
p
 
o
n
l
y
.
 
U
n
a
s
s
i
g
n
e
d
 
v
a
l
u
e
s
 
c
a
n
n
o
t
 
c
a
r
r
y
 
o
v
e
r
 
f
r
o
m
 
a
 
p
l
a
y
e
r
'
s
 
p
r
e
v
i
o
u
s
m
a
t
c
h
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
s
 
w
i
t
h
 
n
o
 
l
o
c
a
l
 
a
s
s
i
g
n
m
e
n
t
s
.
 
T
h
i
s
 
i
n
c
l
u
d
e
s
 
a
c
o
-
o
p
 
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
 
n
e
x
t
 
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
 
a
 
r
e
t
r
i
e
d
 
m
i
s
s
i
o
n
,
 
w
h
e
r
e
 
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
 
g
a
m
e
 
k
e
e
p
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
 
m
i
s
s
i
o
n
'
s
 
u
n
a
s
s
i
g
n
e
d
 
l
o
c
a
l
s
.
 
N
e
t
w
o
r
k
 
r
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
j
o
i
n
 
a
r
e
 
u
n
c
h
a
n
g
e
d
:
e
a
c
h
 
r
u
n
s
 
i
n
 
a
 
n
e
w
l
y
 
s
t
a
r
t
e
d
 
g
a
m
e
,
 
s
o
 
i
t
 
n
e
v
e
r
 
h
a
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
 
m
a
t
c
h
 
t
o
 
c
a
r
r
y
 
f
r
o
m
.
W
a
t
c
h
i
n
g
 
l
o
a
d
s
 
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
 
g
a
m
e
,
 
s
o
 
a
 
w
a
t
c
h
e
r
 
w
h
o
 
p
l
a
y
e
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
 
m
a
t
c
h
 
n
o
l
o
n
g
e
r
 
c
a
r
r
i
e
s
 
i
t
s
 
l
o
c
a
l
s
 
e
i
t
h
e
r
.
 
L
o
a
d
i
n
g
 
a
 
s
a
v
e
 
k
e
e
p
s
 
i
t
s
 
s
a
v
e
d
 
v
a
r
i
a
b
l
e
s
.
 
O
f
f
l
i
n
e
 
s
k
i
r
m
i
s
h
 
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
 
l
o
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
 
o
r
i
g
i
n
a
l
 
g
a
m
e
'
s
 
l
o
c
a
l
 
v
a
r
i
a
b
l
e
 
c
a
r
r
y
o
v
e
r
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
 
p
a
c
k
e
t
s
:
 
m
i
x
e
d
 
b
u
i
l
d
s
a
r
e
 
r
e
f
u
s
e
d
 
b
y
 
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
 
b
u
i
l
d
 
c
h
e
c
k
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
r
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
 
e
a
r
l
i
e
r
c
a
r
r
y
o
v
e
r
 
b
e
h
a
v
i
o
r
.
E
a
c
h
 
n
e
w
 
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
 
m
a
t
c
h
 
a
l
s
o
 
r
e
b
u
i
l
d
s
 
m
u
t
a
b
l
e
 
R
u
l
e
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
o
z
e
n
 
s
t
a
r
t
u
p
s
o
u
r
c
e
s
 
a
n
d
 
t
h
e
 
r
o
o
m
'
s
 
c
u
r
r
e
n
t
 
o
p
t
i
o
n
s
.
 
T
h
i
s
 
i
n
c
l
u
d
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
/
c
o
l
o
r
 
c
h
o
i
c
e
s
s
h
o
w
n
 
b
e
f
o
r
e
 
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
 
t
h
e
 
R
u
l
e
s
 
u
s
e
d
 
f
o
r
 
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
 
a
g
r
e
e
m
e
n
t
 
a
n
d
 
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
A
 
p
r
e
v
i
o
u
s
 
m
a
p
'
s
 
s
c
a
l
a
r
s
 
o
r
 
e
x
t
r
a
 
T
y
p
e
s
 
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
 
d
e
f
a
u
l
t
s
 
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
 
r
o
o
m
.
O
f
f
l
i
n
e
 
l
o
a
d
s
 
k
e
e
p
 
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
 
r
e
t
a
i
n
i
n
g
 
r
e
s
e
t
.
 
N
o
 
p
a
c
k
e
t
 
c
h
a
n
g
e
s
 
a
r
e
 
r
e
q
u
i
r
e
d
;
m
i
x
e
d
 
b
u
i
l
d
s
 
u
s
e
 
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
 
r
e
f
u
s
a
l
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
r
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
 
e
a
r
l
i
e
r
 
r
e
t
e
n
t
i
o
n
.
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
 
a
 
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
 
f
r
o
m
 
t
h
a
t
 
s
a
m
e
 
d
a
t
a
:
 
t
h
e
 
r
u
l
e
s
,
 
m
o
d
e
a
n
d
 
m
a
p
,
 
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
 
l
o
a
d
s
 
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
y
e
r
'
s
[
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
]
(
a
r
e
s
.
m
d
#
t
h
e
-
a
r
e
s
-
s
e
t
t
i
n
g
)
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
u
l
e
s
 
a
g
r
e
e
m
e
n
t
 
c
o
v
e
r
s
 
w
h
e
r
e
 
i
t
d
e
c
i
d
e
s
 
w
h
i
c
h
 
g
a
m
e
 
o
p
e
n
s
 
a
n
d
 
a
 
m
a
t
c
h
'
s
 
s
t
a
r
t
 
w
h
e
r
e
 
i
t
 
d
e
c
i
d
e
s
 
w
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
(
[
b
e
l
o
w
]
(
#
r
o
o
m
-
r
u
l
e
s
)
)
.
 
W
i
t
h
*
*
N
o
 
m
o
d
*
*
 
s
e
l
e
c
t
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
t
t
i
n
g
 
o
n
 
A
u
t
o
,
 
t
h
e
 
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
'
s
 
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
 
i
s
 
i
g
n
o
r
e
d
 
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
 
k
e
e
p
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
 
a
r
c
h
i
v
e
 
o
r
d
e
r
 
a
n
d
 
I
N
I
 
r
e
a
d
e
r
s
.
 
A
 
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
c
a
n
 
l
o
a
d
 
i
t
s
 
o
w
n
 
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
 
o
r
 
u
s
e
 
t
h
e
 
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
'
s
 
c
o
p
y
;
 
t
h
a
t
 
g
a
m
e
'
s
 
I
N
I
s
 
a
n
d
r
u
l
e
s
 
a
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
.
 
W
i
t
h
o
u
t
 
i
t
 
A
r
e
s
 
p
l
a
y
s
 
o
n
l
y
f
r
o
m
 
A
r
e
s
 
k
e
y
s
 
i
n
 
t
h
e
 
r
u
l
e
s
,
 
m
o
d
e
 
o
r
 
m
a
p
,
 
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
 
(
[
A
r
e
s
]
(
a
r
e
s
.
m
d
)
)
.
A
 
g
a
m
e
 
l
o
a
d
i
n
g
 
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
 
a
d
d
s
 
o
n
e
 
b
y
t
e
 
t
o
 
t
h
e
 
r
u
l
e
s
 
d
i
g
e
s
t
,
 
s
o
 
i
t
s
 
d
i
g
e
s
t
 
d
i
f
f
e
r
s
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
 
f
i
l
e
s
 
r
e
a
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
;
 
a
 
g
a
m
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
 
a
d
d
s
 
n
o
t
h
i
n
g
.
P
l
a
y
e
r
s
 
o
n
 
o
n
e
 
b
u
i
l
d
 
r
e
a
c
h
 
t
h
e
 
s
a
m
e
 
a
n
s
w
e
r
.
 
O
l
d
e
r
 
b
u
i
l
d
s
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
 
t
h
o
s
e
 
t
h
a
t
l
o
a
d
 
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
 
w
i
t
h
 
N
o
 
m
o
d
 
s
e
l
e
c
t
e
d
,
 
a
r
e
 
r
e
f
u
s
e
d
 
b
y
 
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
b
u
i
l
d
 
c
h
e
c
k
.
 
A
 
r
o
l
l
b
a
c
k
 
r
e
s
t
o
r
e
s
 
t
h
a
t
 
b
u
i
l
d
'
s
 
e
a
r
l
i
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
 
a
n
d
 
I
N
I
 
r
e
a
d
i
n
g
.
A
r
e
s
 
n
e
e
d
s
 
n
o
 
b
u
i
l
d
 
f
e
a
t
u
r
e
;
 
t
h
e
 
r
e
t
i
r
e
d
 
`
a
r
e
s
`
 
f
e
a
t
u
r
e
'
s
 
`
f
a
l
s
e
`
 
i
s
 
k
e
p
t
 
o
n
l
y
 
i
n
 
t
h
e
r
e
p
l
a
y
 
a
n
d
 
s
a
v
e
 
r
u
l
e
s
 
h
a
s
h
 
(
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
)
.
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
s
 
d
e
c
i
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
 
s
a
m
e
 
r
u
l
e
s
,
 
m
o
d
e
 
a
n
d
 
m
a
p
(
[
t
h
e
 
P
h
o
b
o
s
 
s
w
i
t
c
h
]
(
p
h
o
b
o
s
.
m
d
#
t
h
e
-
p
h
o
b
o
s
-
s
w
i
t
c
h
)
)
 
a
n
d
 
a
d
d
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
 
t
h
e
d
i
g
e
s
t
,
 
s
o
 
p
l
a
y
e
r
s
 
o
n
 
o
n
e
 
b
u
i
l
d
 
r
e
a
c
h
 
t
h
e
 
s
a
m
e
 
a
n
s
w
e
r
;
 
o
l
d
e
r
 
b
u
i
l
d
s
 
a
r
e
 
r
e
f
u
s
e
d
b
y
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
.
T
h
e
 
r
u
l
e
s
 
a
g
r
e
e
m
e
n
t
 
i
s
 
o
n
e
 
d
i
g
e
s
t
 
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
'
s
 
r
u
l
e
s
 
s
o
u
r
c
e
s
(
`
P
r
o
c
e
s
s
A
s
s
e
t
s
:
:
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
d
i
g
e
s
t
`
)
.
 
W
i
t
h
 
*
*
N
o
 
m
o
d
*
*
 
s
e
l
e
c
t
e
d
,
 
t
h
e
o
p
t
i
o
n
a
l
 
`
l
a
n
g
r
u
l
e
.
i
n
i
`
 
i
s
 
n
e
i
t
h
e
r
 
l
o
a
d
e
d
 
n
o
r
 
i
n
c
l
u
d
e
d
 
i
n
 
a
g
r
e
e
m
e
n
t
 
o
r
 
c
h
a
n
g
e
d
-
f
i
l
e
c
h
e
c
k
s
,
 
e
v
e
n
 
w
h
e
n
 
i
t
 
c
o
m
e
s
 
f
r
o
m
 
a
 
l
a
n
g
u
a
g
e
 
a
r
c
h
i
v
e
.
 
S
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
s
 
r
e
t
a
i
n
 
t
h
a
t
l
a
y
e
r
 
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
 
i
t
.
 
T
r
a
n
s
l
a
t
e
d
 
`
.
c
s
f
`
 
t
e
x
t
 
s
t
i
l
l
 
l
o
a
d
s
.
 
M
i
x
e
d
 
b
u
i
l
d
s
 
a
r
e
 
r
e
f
u
s
e
d
b
y
 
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
 
b
u
i
l
d
 
c
h
e
c
k
;
 
a
 
r
o
l
l
b
a
c
k
 
r
e
s
t
o
r
e
s
 
t
h
a
t
 
b
u
i
l
d
'
s
 
L
A
N
G
R
U
L
E
 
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
T
h
e
 
a
g
r
e
e
m
e
n
t
 
a
l
s
o
 
c
o
v
e
r
s
 
e
a
c
h
 
t
h
e
a
t
e
r
'
s
 
I
N
I
 
(
`
m
a
p
:
:
t
h
e
a
t
e
r
:
:
t
h
e
a
t
e
r
_
i
n
i
_
n
a
m
e
s
`
:
 
t
h
e
 
f
i
l
e
[
`
t
h
e
a
t
e
r
_
s
u
f
f
i
x
`
]
(
i
n
i
-
r
o
o
t
s
.
m
d
)
 
s
e
l
e
c
t
s
,
 
e
l
s
e
 
t
h
e
 
s
t
o
c
k
 
n
a
m
e
 
s
u
c
h
 
a
s
 
`
s
n
o
w
m
d
.
i
n
i
`
)
,
w
h
o
s
e
 
t
i
l
e
s
e
t
s
 
d
e
c
i
d
e
 
e
a
c
h
 
c
e
l
l
'
s
 
l
a
n
d
 
a
n
d
 
h
e
i
g
h
t
.
 
W
i
t
h
 
a
 
m
o
d
 
i
n
 
u
s
e
 
i
t
 
i
s
 
t
h
e
 
I
N
I
 
t
h
e
t
h
e
a
t
e
r
 
l
o
a
d
e
r
 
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
 
a
g
r
e
e
m
e
n
t
 
a
l
s
o
 
c
o
v
e
r
s
 
t
h
e
 
t
h
e
a
t
e
r
 
t
i
l
e
s
 
t
h
e
g
a
m
e
 
f
o
l
d
e
r
 
c
h
a
n
g
e
s
 
(
`
m
a
p
:
:
t
h
e
a
t
e
r
:
:
c
h
a
n
g
e
d
_
t
i
l
e
s
`
,
 
f
o
u
n
d
 
o
n
c
e
 
p
e
r
 
p
r
o
c
e
s
s
)
:
 
b
y
 
n
a
m
e
 
a
n
d
c
o
n
t
e
n
t
,
 
e
a
c
h
 
t
i
l
e
 
f
i
l
e
 
a
 
t
h
e
a
t
e
r
 
r
e
a
d
s
 
w
h
o
s
e
 
b
y
t
e
s
 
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
 
t
h
e
 
o
n
e
s
 
a
 
r
e
t
a
i
l
 
i
n
s
t
a
l
l
r
e
a
d
s
,
 
v
a
r
i
a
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
d
,
 
s
i
n
c
e
 
m
a
p
 
l
o
a
d
i
n
g
 
p
i
c
k
s
 
e
a
c
h
 
c
e
l
l
'
s
 
v
a
r
i
a
n
t
 
b
y
 
h
o
w
 
m
a
n
y
 
i
t
s
 
t
i
l
e
h
a
s
.
 
A
 
t
h
e
a
t
e
r
 
M
I
X
 
t
h
a
t
 
t
a
k
e
s
 
a
 
r
e
t
a
i
l
 
o
n
e
'
s
 
p
l
a
c
e
 
c
o
u
n
t
s
 
e
v
e
n
 
i
f
 
i
t
 
d
o
e
s
 
n
o
t
 
o
p
e
n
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
 
g
a
m
e
 
(
*
*
N
o
 
m
o
d
*
*
)
 
a
g
r
e
e
s
 
o
n
 
t
h
e
 
t
h
e
a
t
e
r
 
I
N
I
s
 
a
 
r
e
t
a
i
l
 
i
n
s
t
a
l
l
 
s
h
i
p
s
 
a
n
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
 
f
o
l
d
e
r
'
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
 
a
 
t
i
l
e
 
p
a
c
k
 
i
n
 
`
e
x
p
a
n
d
m
d
0
6
.
m
i
x
`
,
 
o
u
t
 
o
f
 
t
h
e
a
g
r
e
e
m
e
n
t
.
 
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
,
 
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
 
m
a
d
e
 
f
o
r
 
a
 
r
o
o
m
 
a
n
d
 
a
 
r
e
p
l
a
y
 
o
f
 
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
 
t
h
e
a
t
e
r
 
I
N
I
,
 
t
i
l
e
s
 
a
n
d
 
t
i
l
e
 
p
a
l
e
t
t
e
 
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
 
g
a
m
e
 
f
o
l
d
e
r
 
h
o
l
d
s
(
`
m
a
p
:
:
t
h
e
a
t
e
r
:
:
T
e
r
r
a
i
n
F
i
l
e
s
:
:
O
r
i
g
i
n
a
l
`
)
,
 
w
h
e
n
 
e
v
e
r
y
 
t
i
l
e
 
t
h
e
 
m
a
p
 
n
a
m
e
s
 
e
x
i
s
t
s
 
a
m
o
n
g
t
h
e
m
 
(
`
l
o
a
d
i
n
g
:
:
i
n
i
t
:
:
l
o
a
d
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
a
t
e
r
`
)
,
 
s
o
 
p
l
a
y
e
r
s
 
w
h
o
s
e
 
t
e
r
r
a
i
n
 
f
i
l
e
s
 
d
i
f
f
e
r
 
l
o
a
d
o
n
e
 
w
o
r
l
d
.
 
A
 
m
a
t
c
h
 
w
h
o
s
e
 
m
a
p
 
n
a
m
e
s
 
a
n
o
t
h
e
r
 
t
i
l
e
 
r
e
a
d
s
 
t
h
e
 
g
a
m
e
 
f
o
l
d
e
r
'
s
 
t
e
r
r
a
i
n
,
 
a
n
d
 
i
t
s
s
t
a
r
t
 
a
g
r
e
e
m
e
n
t
 
t
h
e
n
 
n
a
m
e
s
 
t
h
o
s
e
 
f
i
l
e
s
 
(
`
P
r
o
c
e
s
s
A
s
s
e
t
s
:
:
m
a
t
c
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
d
i
g
e
s
t
`
)
:
 
p
l
a
y
e
r
s
w
h
o
s
e
 
t
e
r
r
a
i
n
 
f
i
l
e
s
 
d
i
f
f
e
r
 
a
r
e
 
r
e
f
u
s
e
d
 
a
t
 
t
h
a
t
 
s
t
a
r
t
,
 
e
a
c
h
 
g
a
m
e
 
n
a
m
i
n
g
 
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
 
f
i
l
e
s
i
t
 
r
e
a
d
,
 
a
n
d
 
n
o
t
 
b
e
f
o
r
e
.
 
S
k
i
r
m
i
s
h
 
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
 
r
e
a
d
 
t
h
e
 
g
a
m
e
 
f
o
l
d
e
r
'
s
 
t
e
r
r
a
i
n
 
a
s
 
b
e
f
o
r
e
.
A
 
g
a
m
e
 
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
 
t
h
i
s
 
r
u
l
e
 
i
s
 
a
n
o
t
h
e
r
 
v
e
r
s
i
o
n
 
a
n
d
 
i
s
 
r
e
f
u
s
e
d
 
b
y
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
 
f
i
r
s
t
;
a
 
r
o
l
l
b
a
c
k
 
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
 
t
e
r
r
a
i
n
 
f
i
l
e
s
 
a
s
 
t
h
a
t
 
b
u
i
l
d
 
d
i
d
.
T
h
e
 
A
I
 
I
N
I
 
(
`
a
i
m
d
.
i
n
i
`
)
 
i
s
 
r
e
a
d
 
b
y
 
a
 
l
i
k
e
 
r
u
l
e
.
 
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
 
o
f
 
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
 
g
a
m
e
t
h
a
t
 
s
e
a
t
s
 
n
o
 
c
o
m
p
u
t
e
r
 
(
`
S
k
i
r
m
i
s
h
L
a
u
n
c
h
S
e
s
s
i
o
n
:
:
s
e
a
t
s
_
c
o
m
p
u
t
e
r
s
`
:
 
n
o
 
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
 
a
n
d
n
o
t
 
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
;
 
a
 
c
a
m
p
a
i
g
n
 
r
o
o
m
 
a
l
w
a
y
s
 
s
e
a
t
s
 
o
n
e
)
 
r
e
a
d
s
 
t
h
e
 
A
I
 
I
N
I
 
a
 
r
e
t
a
i
l
 
i
n
s
t
a
l
l
s
h
i
p
s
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
e
 
g
a
m
e
 
f
o
l
d
e
r
 
h
o
l
d
s
 
(
`
r
e
t
a
i
l
_
s
o
u
r
c
e
s
:
:
m
a
t
c
h
_
a
i
_
f
i
l
e
`
)
:
 
n
o
 
h
o
u
s
e
 
i
n
 
i
t
r
u
n
s
 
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
 
t
e
a
m
s
,
 
a
n
d
 
a
 
t
e
a
m
 
a
 
m
a
p
'
s
 
t
r
i
g
g
e
r
 
c
r
e
a
t
e
s
 
i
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
 
g
a
m
e
'
s
 
f
o
r
e
v
e
r
y
 
p
l
a
y
e
r
.
 
I
t
s
 
r
u
l
e
s
 
a
g
r
e
e
m
e
n
t
 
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
a
t
 
c
o
p
y
(
`
P
r
o
c
e
s
s
A
s
s
e
t
s
:
:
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
m
a
t
c
h
_
r
u
l
e
s
_
d
i
g
e
s
t
`
)
,
 
a
n
d
 
s
o
 
d
o
e
s
 
t
h
e
 
j
o
i
n
,
 
w
h
i
c
h
 
i
s
 
m
a
d
e
b
e
f
o
r
e
 
a
 
r
o
o
m
 
k
n
o
w
s
 
w
h
o
m
 
i
t
 
s
e
a
t
s
.
 
S
o
 
a
 
p
l
a
y
e
r
 
w
h
o
s
e
 
g
a
m
e
 
f
o
l
d
e
r
 
c
h
a
n
g
e
s
 
o
n
l
y
 
t
h
e
 
A
I
 
I
N
I
j
o
i
n
s
 
a
n
y
 
r
o
o
m
 
a
n
d
 
p
l
a
y
s
 
i
t
s
 
m
a
t
c
h
e
s
 
o
f
 
h
u
m
a
n
 
p
l
a
y
e
r
s
.
 
W
h
e
n
 
t
h
e
 
h
o
s
t
 
s
e
a
t
s
 
a
 
c
o
m
p
u
t
e
r
 
t
h
e
r
o
o
m
'
s
 
s
e
t
t
i
n
g
s
 
c
h
a
n
g
e
,
 
e
v
e
r
y
 
g
a
m
e
 
s
e
n
d
s
 
i
t
s
 
a
g
r
e
e
m
e
n
t
 
a
g
a
i
n
,
 
n
o
w
 
w
i
t
h
 
t
h
e
 
A
I
 
I
N
I
 
i
t
s
f
o
l
d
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
y
e
r
 
w
h
o
s
e
 
f
i
l
e
 
d
i
f
f
e
r
s
 
i
s
 
n
a
m
e
d
 
a
n
d
 
r
e
f
u
s
e
d
 
a
s
 
o
n
 
a
n
y
 
r
u
l
e
s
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
,
 
b
e
f
o
r
e
 
t
h
e
 
m
a
t
c
h
 
l
o
a
d
s
.
 
A
 
m
a
t
c
h
 
t
h
a
t
 
s
e
a
t
s
 
a
 
c
o
m
p
u
t
e
r
,
 
a
 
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
'
s
 
g
a
m
e
,
a
 
g
a
m
e
 
w
h
o
s
e
 
A
I
 
r
o
o
t
 
i
s
 
n
o
t
 
Y
R
'
s
,
 
s
k
i
r
m
i
s
h
 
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
 
r
e
a
d
 
t
h
e
 
g
a
m
e
 
f
o
l
d
e
r
'
s
 
A
I
 
I
N
I
 
a
s
b
e
f
o
r
e
.
 
A
 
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
 
d
i
g
e
s
t
 
a
n
d
 
p
a
r
t
s
 
(
`
-
-
p
r
o
b
e
`
,
 
`
E
x
p
e
c
t
e
d
R
u
l
e
s
D
i
g
e
s
t
`
)
 
a
r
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
a
n
y
o
n
e
 
i
s
 
s
e
a
t
e
d
 
a
n
d
 
s
t
i
l
l
 
c
o
m
p
a
r
e
 
t
h
e
 
f
o
l
d
e
r
'
s
;
 
i
t
s
 
m
a
t
c
h
 
r
e
a
d
s
 
b
y
 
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
 
a
s
 
a
r
o
o
m
'
s
.
 
Q
u
i
c
k
 
M
a
t
c
h
 
s
t
i
l
l
 
e
n
d
s
 
a
 
s
e
a
r
c
h
 
f
o
r
 
a
 
c
h
a
n
g
e
d
 
A
I
 
I
N
I
 
b
e
f
o
r
e
 
i
t
 
q
u
e
u
e
s
.
 
N
o
t
h
i
n
g
n
e
w
 
i
s
 
e
x
c
h
a
n
g
e
d
:
 
a
 
g
a
m
e
 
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
 
t
h
i
s
 
r
u
l
e
 
i
s
 
a
n
o
t
h
e
r
 
v
e
r
s
i
o
n
 
a
n
d
 
i
s
 
r
e
f
u
s
e
d
 
b
y
 
t
h
e
b
u
i
l
d
 
c
h
e
c
k
 
f
i
r
s
t
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
r
e
a
d
s
 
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
s
 
t
h
e
 
f
o
l
d
e
r
'
s
 
A
I
 
I
N
I
 
a
s
 
t
h
a
t
 
b
u
i
l
d
d
i
d
.
 
W
i
t
h
 
a
m
o
d
 
i
n
 
u
s
e
 
(
[
m
o
d
d
i
n
g
 
g
u
i
d
e
]
(
m
o
d
d
i
n
g
.
m
d
#
t
h
e
-
m
o
d
s
-
f
o
l
d
e
r
)
)
 
i
t
 
a
l
s
o
 
c
o
v
e
r
s
 
e
v
e
r
y
 
f
i
l
e
 
i
n
 
t
h
e
 
m
o
d
'
s
f
o
l
d
e
r
 
b
u
t
 
`
m
o
d
.
i
n
i
`
,
 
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
 
a
n
d
 
`
m
o
d
-
f
i
l
e
s
.
t
x
t
`
,
 
b
y
 
p
a
t
h
 
a
n
d
 
c
o
n
t
e
n
t
,
 
s
o
 
p
l
a
y
e
r
s
 
w
h
o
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
 
m
o
d
 
d
i
f
f
e
r
 
a
r
e
r
e
f
u
s
e
d
 
a
s
 
o
n
 
a
n
y
 
r
u
l
e
s
 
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
.
 
A
 
f
i
l
e
 
t
h
a
t
 
o
n
l
y
 
s
h
o
w
s
,
 
p
l
a
y
s
 
o
r
 
t
e
l
l
s
 
o
n
e
 
p
l
a
y
e
r
s
o
m
e
t
h
i
n
g
 
i
s
 
l
e
f
t
 
o
u
t
 
b
y
 
t
h
e
 
e
n
d
i
n
g
 
o
f
 
i
t
s
 
n
a
m
e
 
(
`
m
o
d
_
f
i
l
e
s
:
:
S
H
O
W
N
_
K
I
N
D
S
`
)
:
 
t
e
x
t
 
t
a
b
l
e
s
(
`
.
c
s
f
`
)
,
 
f
o
n
t
s
 
(
`
.
f
n
t
`
)
,
 
m
o
v
i
e
s
 
(
`
.
b
i
k
`
,
 
`
.
v
q
a
`
)
,
 
p
i
c
t
u
r
e
s
 
o
n
l
y
 
s
c
r
e
e
n
s
 
d
r
a
w
 
(
`
.
p
c
x
`
,
 
`
.
p
n
g
`
,
`
.
j
p
g
`
,
 
`
.
j
p
e
g
`
,
 
`
.
b
m
p
`
,
 
`
.
g
i
f
`
,
 
`
.
i
c
o
`
,
 
`
m
o
u
s
e
.
s
h
a
`
)
 
a
n
d
 
d
o
c
u
m
e
n
t
s
 
(
`
.
t
x
t
`
,
 
`
.
m
d
`
,
 
`
.
p
d
f
`
,
 
`
.
r
t
f
`
,
`
.
h
t
m
`
,
 
`
.
h
t
m
l
`
,
 
`
.
u
r
l
`
,
 
`
.
l
o
g
`
)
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
 
s
i
d
e
 
r
e
a
d
s
 
n
o
 
f
i
l
e
 
o
f
 
t
h
e
s
e
 
k
i
n
d
s
,
 
a
n
d
 
a
R
u
l
e
s
,
 
A
r
t
,
 
A
I
 
o
r
 
m
o
d
e
 
I
N
I
 
o
r
 
a
 
m
a
p
 
t
h
a
t
 
i
n
c
l
u
d
e
s
 
o
n
e
 
i
s
 
c
o
m
p
a
r
e
d
 
a
s
 
i
t
 
w
a
s
 
r
e
a
d
,
 
s
o
 
p
l
a
y
e
r
s
o
f
 
o
n
e
 
m
o
d
 
w
i
t
h
 
a
n
o
t
h
e
r
 
t
r
a
n
s
l
a
t
i
o
n
 
o
r
 
o
t
h
e
r
 
s
c
r
e
e
n
s
 
p
l
a
y
 
t
o
g
e
t
h
e
r
.
 
A
 
s
o
u
n
d
,
 
E
V
A
 
o
r
 
t
h
e
m
e
I
N
I
 
t
h
a
t
 
i
n
c
l
u
d
e
s
 
o
n
e
 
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
 
i
t
,
 
a
s
 
t
h
o
s
e
 
I
N
I
s
 
a
r
e
 
n
o
t
 
w
i
t
h
o
u
t
 
a
 
m
o
d
.
S
o
u
n
d
s
,
 
m
u
s
i
c
 
a
n
d
 
p
a
l
e
t
t
e
s
 
s
t
i
l
l
 
c
o
u
n
t
:
 
t
h
e
s
o
u
n
d
,
 
E
V
A
 
a
n
d
 
t
h
e
m
e
 
l
i
s
t
s
 
n
u
m
b
e
r
 
w
h
a
t
 
a
 
m
a
p
'
s
 
t
r
i
g
g
e
r
s
 
n
a
m
e
,
 
a
 
t
h
e
m
e
 
c
o
u
n
t
s
 
o
n
l
y
 
w
h
i
l
e
i
t
s
 
W
A
V
 
i
s
 
t
h
e
r
e
,
 
a
n
d
 
w
h
e
t
h
e
r
 
a
 
p
a
l
e
t
t
e
 
l
o
a
d
s
 
d
e
c
i
d
e
s
 
a
 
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
 
d
e
a
t
h
 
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
 
S
o
d
o
e
s
 
e
v
e
r
y
 
a
r
c
h
i
v
e
,
 
w
h
i
c
h
 
c
a
n
 
h
o
l
d
 
a
n
y
 
f
i
l
e
 
w
h
a
t
e
v
e
r
 
i
t
 
i
s
 
n
a
m
e
d
 
f
o
r
.
 
N
o
t
h
i
n
g
 
n
e
w
 
i
s
e
x
c
h
a
n
g
e
d
:
 
a
 
g
a
m
e
 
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
 
t
h
i
s
 
i
s
 
a
n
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
 
a
n
d
 
i
s
 
r
e
f
u
s
e
d
 
b
y
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
f
i
r
s
t
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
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
o
s
e
 
f
i
l
e
s
 
a
g
a
i
n
.
 
T
h
e
 
e
f
f
e
c
t
i
v
e
 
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
s
 
f
r
o
m
 
`
m
o
d
.
i
n
i
`
 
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
 
w
h
a
t
 
a
 
m
a
t
c
h
 
p
l
a
y
s
 
a
n
d
 
t
h
e
 
m
o
d
e
s
 
a
n
d
 
m
a
p
s
 
a
 
g
a
m
e
 
o
f
f
e
r
s
 
a
l
s
o
 
t
a
k
e
 
p
a
r
t
 
i
n
 
t
h
i
s
a
g
r
e
e
m
e
n
t
:
 
t
h
e
 
R
u
l
e
s
,
 
A
r
t
,
 
A
I
,
 
m
o
d
e
 
r
o
s
t
e
r
 
a
n
d
 
m
a
p
 
c
a
t
a
l
o
g
 
f
i
l
e
s
(
`
I
n
i
R
o
o
t
s
:
:
a
g
r
e
e
d
_
f
i
l
e
s
`
)
,
 
e
v
e
r
y
 
a
r
c
h
i
v
e
 
n
a
m
e
 
a
n
d
 
t
h
e
 
A
r
e
s
 
r
e
q
u
i
r
e
m
e
n
t
.
 
I
t
s
 
d
i
s
p
l
a
y
m
e
t
a
d
a
t
a
 
d
o
e
s
 
n
o
t
,
 
a
n
d
 
n
e
i
t
h
e
r
 
d
o
 
t
h
e
 
n
a
m
e
s
 
o
f
 
t
h
e
 
s
o
u
n
d
,
 
E
V
A
,
 
t
h
e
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
,
 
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
 
m
a
p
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
i
l
e
s
,
 
i
n
 
`
m
o
d
.
i
n
i
`
 
o
r
 
i
n
 
c
o
n
f
i
g
.
t
o
m
l
'
s
 
`
[
i
n
i
]
`
:
 
t
h
e
y
 
n
a
m
e
 
w
h
a
t
 
a
 
g
a
m
e
p
l
a
y
s
 
a
l
o
u
d
 
o
r
 
s
h
o
w
s
,
 
a
n
d
 
t
w
o
 
g
a
m
e
s
 
t
h
a
t
 
d
i
f
f
e
r
 
o
n
l
y
 
i
n
 
t
h
o
s
e
 
n
a
m
e
s
 
p
l
a
y
 
t
o
g
e
t
h
e
r
.
 
A
n
a
r
c
h
i
v
e
 
n
a
m
e
 
s
t
a
y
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
 
a
r
c
h
i
v
e
 
i
s
 
f
o
r
,
 
s
i
n
c
e
 
i
t
 
m
o
u
n
t
s
 
i
n
t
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
 
o
r
d
e
r
a
n
d
 
c
a
n
 
s
u
p
p
l
y
 
a
n
y
 
f
i
l
e
.
 
A
 
c
l
a
s
s
i
c
 
R
A
2
 
f
o
l
d
e
r
 
m
o
d
'
s
 
d
e
t
e
c
t
e
d
 
r
u
l
e
s
,
 
a
r
t
,
 
A
I
,
 
m
o
d
e
 
a
n
d
a
r
c
h
i
v
e
 
n
a
m
e
s
 
u
s
e
 
t
h
e
s
e
 
s
a
m
e
 
a
g
r
e
e
m
e
n
t
 
f
i
e
l
d
s
.
 
A
 
r
o
l
l
b
a
c
k
 
u
s
e
s
 
t
h
e
 
o
l
d
e
r
 
b
u
i
l
d
'
s
 
f
i
l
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
.
T
h
e
s
e
 
c
h
o
i
c
e
s
 
a
r
e
 
f
r
o
z
e
n
 
a
t
 
s
t
a
r
t
u
p
 
a
n
d
 
r
e
u
s
e
d
 
w
h
e
n
 
t
h
e
 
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
s
 
r
e
b
u
i
l
t
.
F
o
r
 
[
m
o
d
s
 
d
i
s
t
r
i
b
u
t
e
d
 
i
n
 
p
a
r
t
s
]
(
m
o
d
d
i
n
g
.
m
d
#
m
o
d
s
-
d
i
s
t
r
i
b
u
t
e
d
-
i
n
-
p
a
r
t
s
)
,
 
t
h
e
 
c
h
e
c
k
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
 
a
s
s
e
m
b
l
e
d
 
f
i
l
e
s
.
 
Z
I
P
s
 
a
n
d
 
e
x
t
r
a
c
t
e
d
 
f
o
l
d
e
r
s
 
w
i
t
h
 
t
h
e
 
s
a
m
e
 
f
i
l
e
s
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
s
 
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
 
a
g
r
e
e
m
e
n
t
.
N
o
 
p
a
c
k
e
t
 
f
i
e
l
d
s
 
c
h
a
n
g
e
:
 
r
e
l
e
a
s
e
d
 
b
u
i
l
d
s
 
s
t
i
l
l
 
m
e
e
t
 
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
 
b
u
i
l
d
 
c
h
e
c
k
,
 
a
 
m
i
x
e
d
r
o
o
m
 
c
a
n
n
o
t
 
s
t
a
r
t
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
u
s
e
s
 
t
h
a
t
 
b
u
i
l
d
'
s
 
l
o
a
d
i
n
g
 
r
u
l
e
s
 
a
n
d
 
a
g
r
e
e
m
e
n
t
.
A
 
m
o
d
 
t
h
a
t
 
a
d
d
s
 
I
N
I
 
f
i
l
e
s
 
t
o
 
e
v
e
r
y
 
m
a
p
(
[
m
o
d
d
i
n
g
 
g
u
i
d
e
]
(
m
o
d
d
i
n
g
.
m
d
#
a
d
d
-
t
o
-
e
v
e
r
y
-
m
a
p
)
,
 
`
a
p
p
:
:
m
o
d
_
a
d
d
i
t
i
o
n
s
`
)
 
a
l
s
o
 
a
d
d
s
 
t
h
o
s
e
 
f
i
l
e
s
a
s
 
t
h
e
 
g
a
m
e
 
r
e
a
d
 
t
h
e
m
 
f
o
r
 
i
t
s
 
m
a
t
c
h
e
s
,
 
o
n
c
e
 
p
e
r
 
s
t
a
r
t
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
 
w
h
o
s
e
 
f
i
l
e
 
c
h
a
n
g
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
 
i
s
 
r
e
f
u
s
e
d
 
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
 
p
l
a
y
i
n
g
 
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
a
p
s
;
 
o
l
d
e
r
 
b
u
i
l
d
s
 
a
r
e
 
r
e
f
u
s
e
d
 
b
y
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
p
l
a
y
s
 
t
h
e
m
 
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
 
m
o
d
'
s
 
f
i
l
e
s
.
 
T
h
e
 
f
i
l
e
s
 
a
r
e
 
r
e
a
d
 
o
n
c
e
,
 
s
t
a
r
t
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
 
p
l
a
y
e
r
o
p
e
n
s
 
N
e
t
w
o
r
k
 
o
r
 
I
n
t
e
r
n
e
t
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
 
m
o
r
e
 
i
s
 
e
x
c
h
a
n
g
e
d
.
 
A
 
g
a
m
e
 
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
 
t
h
e
 
m
o
d
f
i
l
e
s
,
 
t
h
e
 
t
h
e
a
t
e
r
 
I
N
I
s
 
o
r
 
t
h
e
i
r
 
t
i
l
e
s
 
w
e
r
e
 
c
o
m
p
a
r
e
d
 
i
s
 
a
n
o
t
h
e
r
 
v
e
r
s
i
o
n
 
a
n
d
 
i
s
r
e
f
u
s
e
d
 
b
y
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
 
f
i
r
s
t
;
 
a
 
r
o
l
l
b
a
c
k
 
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
 
e
a
r
l
i
e
r
 
d
i
g
e
s
t
 
f
o
r
 
e
v
e
r
y
o
n
e
o
n
 
t
h
a
t
 
b
u
i
l
d
.
 
Q
u
i
c
k
 
M
a
t
c
h
 
p
l
a
y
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
 
g
a
m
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
t
c
h
b
o
t
 
p
a
i
r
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
r
u
l
e
s
 
h
a
s
h
,
 
s
o
 
a
 
c
l
i
e
n
t
 
e
n
d
s
 
i
t
s
 
s
e
a
r
c
h
 
b
e
f
o
r
e
 
i
t
 
q
u
e
u
e
s
 
w
i
t
h
 
a
 
m
e
s
s
a
g
e
 
s
a
y
i
n
g
 
w
h
a
t
 
t
o
t
u
r
n
 
o
f
f
,
 
f
o
r
 
t
h
e
 
f
i
r
s
t
 
o
f
 
w
h
a
t
 
i
t
 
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
e
 
o
r
i
g
i
n
a
l
 
g
a
m
e
(
`
a
g
r
e
e
m
e
n
t
:
:
o
r
i
g
i
n
a
l
_
g
a
m
e
_
c
h
a
n
g
e
s
`
)
:
 
a
 
m
o
d
 
i
n
 
u
s
e
;
 
R
u
l
e
s
,
 
A
r
t
,
 
A
I
,
 
m
o
d
e
 
r
o
s
t
e
r
 
o
r
 
m
a
p
c
a
t
a
l
o
g
 
`
[
i
n
i
]
`
 
r
o
o
t
s
 
o
r
 
a
 
`
t
h
e
a
t
e
r
_
s
u
f
f
i
x
`
 
i
n
 
c
o
n
f
i
g
.
t
o
m
l
 
o
t
h
e
r
 
t
h
a
n
 
Y
R
'
s
;
 
t
h
e
[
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
]
(
a
r
e
s
.
m
d
#
t
h
e
-
a
r
e
s
-
s
e
t
t
i
n
g
)
 
O
n
 
(
O
f
f
 
o
p
e
n
s
 
t
h
e
 
g
a
m
e
 
A
u
t
o
 
o
p
e
n
s
 
a
n
d
 
i
s
 
n
o
c
h
a
n
g
e
)
;
 
g
a
m
e
-
f
o
l
d
e
r
 
f
i
l
e
s
 
t
h
a
t
 
c
h
a
n
g
e
 
a
 
c
o
m
p
a
r
e
d
 
I
N
I
 
(
R
u
l
e
s
,
 
A
r
t
,
 
A
I
,
 
M
P
M
o
d
e
s
M
D
 
a
n
d
 
t
h
e
 
m
o
d
e
 
I
N
I
s
,
 
C
o
o
p
C
a
m
p
M
D
)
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
l
 
c
o
p
y
;
 
a
 
c
o
p
y
 
f
r
o
m
 
a
 
r
e
t
a
i
l
a
r
c
h
i
v
e
 
(
`
l
a
n
g
m
d
.
m
i
x
`
,
 
`
l
a
n
g
u
a
g
e
.
m
i
x
`
,
 
`
e
x
p
a
n
d
m
d
0
1
.
m
i
x
`
,
 
`
r
a
2
m
d
.
m
i
x
`
,
 
`
r
a
2
.
m
i
x
`
)
 
c
o
u
n
t
s
 
a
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
,
 
a
n
d
 
a
n
o
t
h
e
r
 
I
N
I
 
i
s
 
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
 
r
e
t
a
i
l
 
a
r
c
h
i
v
e
s
'
 
o
w
n
 
e
n
t
r
y
,
 
e
l
s
e
`
r
a
2
m
d
.
m
i
x
`
'
s
 
`
l
o
c
a
l
m
d
.
m
i
x
`
 
(
`
r
e
t
a
i
l
_
s
o
u
r
c
e
s
:
:
f
i
l
e
s
_
c
h
a
n
g
i
n
g
_
s
h
i
p
p
e
d
_
i
n
i
s
`
)
,
 
f
o
u
n
d
 
a
t
s
t
a
r
t
u
p
;
 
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
 
n
a
m
e
s
 
t
h
r
e
e
 
a
n
d
 
c
o
u
n
t
s
 
t
h
e
 
r
e
s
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
 
l
o
g
 
l
i
s
t
s
.
 
T
e
r
r
a
i
n
 
f
i
l
e
s
i
n
 
t
h
e
 
g
a
m
e
 
f
o
l
d
e
r
 
d
o
 
n
o
t
 
c
o
u
n
t
:
 
Q
u
i
c
k
 
M
a
t
c
h
'
s
 
m
a
t
c
h
e
s
 
r
e
a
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
 
t
e
r
r
a
i
n
 
(
a
b
o
v
e
)
.
 
P
e
r
s
o
n
a
l
r
u
l
e
s
,
 
T
e
r
r
a
i
n
 
D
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
,
 
t
h
e
 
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
 
a
n
d
 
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
r
o
d
u
c
t
i
o
n
 
Q
u
e
u
e
n
e
e
d
 
n
o
t
h
i
n
g
:
 
Q
u
i
c
k
 
M
a
t
c
h
'
s
 
r
o
o
m
 
h
a
s
 
n
o
[
r
o
o
m
 
r
u
l
e
s
]
(
#
r
o
o
m
-
r
u
l
e
s
)
,
 
s
o
 
i
t
s
 
m
a
t
c
h
 
p
l
a
y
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
m
.
 
A
 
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
 
n
o
n
e
 
o
f
t
h
e
s
e
 
c
a
t
c
h
e
s
 
s
t
i
l
l
 
m
e
e
t
s
 
t
h
e
 
g
u
e
s
t
'
s
 
a
d
m
i
s
s
i
o
n
:
 
a
f
t
e
r
 
`
W
O
L
:
M
a
t
c
h
E
r
r
o
r
J
o
i
n
i
n
g
G
a
m
e
`
 
i
t
s
s
t
a
t
u
s
 
p
a
g
e
 
s
a
y
s
 
t
h
e
 
g
a
m
e
s
 
d
i
f
f
e
r
 
(
`
V
E
R
A
:
M
a
t
c
h
S
t
a
r
t
M
i
s
m
a
t
c
h
`
)
,
 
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
s
 
b
o
t
h
h
a
s
h
e
s
,
 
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
 
g
o
e
s
 
o
n
 
a
f
t
e
r
 
t
h
e
 
s
t
a
g
e
 
t
i
m
e
o
u
t
;
 
t
h
e
 
h
o
s
t
 
o
n
l
y
 
t
i
m
e
s
 
o
u
t
.
 
T
h
i
s
a
d
d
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
 
w
h
a
t
 
g
a
m
e
,
 
l
o
b
b
y
 
a
n
d
 
r
e
l
a
y
 
e
x
c
h
a
n
g
e
.
E
v
e
r
y
 
g
a
m
e
 
n
a
m
e
s
 
i
t
s
 
v
e
r
s
i
o
n
 
a
n
d
 
b
u
i
l
d
 
w
h
e
n
 
i
t
 
s
i
g
n
s
 
i
n
 
(
`
V
e
r
a
-
V
e
r
s
i
o
n
`
 
a
n
d
 
`
V
e
r
a
-
B
u
i
l
d
`
,
d
o
c
s
/
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
 
"
S
i
g
n
-
i
n
 
h
e
a
d
e
r
s
"
)
;
 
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
 
s
e
n
d
s
 
e
v
e
r
y
 
s
i
g
n
-
i
n
 
h
e
a
d
e
r
 
t
h
e
d
e
s
k
t
o
p
'
s
 
d
o
e
s
 
b
u
t
 
f
e
d
e
r
a
t
i
o
n
 
(
`
l
i
v
e
_
s
e
r
v
i
c
e
:
:
h
t
t
p
:
:
s
i
g
n
_
i
n
_
h
e
a
d
e
r
s
`
)
.
 
T
h
e
 
l
o
b
b
y
 
c
o
m
p
a
r
e
s
t
w
o
 
g
a
m
e
s
'
 
b
u
i
l
d
s
 
w
h
e
n
 
b
o
t
h
 
n
a
m
e
 
o
n
e
,
 
e
l
s
e
 
t
h
e
i
r
 
v
e
r
s
i
o
n
s
.
 
T
w
o
 
g
a
m
e
s
 
t
h
a
t
 
b
o
t
h
 
n
a
m
e
 
a
b
u
i
l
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
 
s
e
e
 
n
o
 
r
o
o
m
 
o
r
 
m
a
t
c
h
 
t
o
 
w
a
t
c
h
 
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
 
b
u
i
l
d
,
 
a
n
d
 
Q
u
i
c
k
 
M
a
t
c
h
 
d
o
e
s
n
o
t
 
p
a
i
r
 
t
h
e
m
,
 
w
h
e
r
e
 
t
h
e
 
s
t
a
r
t
 
w
o
u
l
d
 
b
e
 
r
e
f
u
s
e
d
.
 
W
h
e
r
e
 
o
n
e
 
n
a
m
e
s
 
n
o
 
b
u
i
l
d
,
 
s
u
c
h
 
a
s
 
a
r
e
l
e
a
s
e
d
 
g
a
m
e
,
 
w
h
i
c
h
 
n
a
m
e
s
 
o
n
l
y
 
i
t
s
 
v
e
r
s
i
o
n
 
i
n
 
i
t
s
 
U
s
e
r
-
A
g
e
n
t
,
 
t
h
e
i
r
 
v
e
r
s
i
o
n
s
 
d
e
c
i
d
e
 
a
s
b
e
f
o
r
e
,
 
a
n
d
 
t
w
o
 
b
u
i
l
d
s
 
o
f
 
o
n
e
 
v
e
r
s
i
o
n
 
c
a
n
 
s
t
i
l
l
 
m
e
e
t
 
a
n
d
 
b
e
 
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
s
t
a
r
t
.
 
A
l
o
b
b
y
 
t
h
a
t
 
d
o
e
s
 
n
o
t
 
r
e
a
d
 
t
h
e
 
h
e
a
d
e
r
s
 
i
g
n
o
r
e
s
 
t
h
e
m
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
o
f
 
g
a
m
e
 
o
r
 
l
o
b
b
y
c
o
m
p
a
r
e
s
 
v
e
r
s
i
o
n
s
 
a
g
a
i
n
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
 
g
a
t
e
w
a
y
 
m
u
s
t
 
f
o
r
w
a
r
d
 
t
h
e
m
:
 
a
n
 
o
l
d
e
r
 
o
n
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
m
 
a
t
 
i
t
s
 
C
O
R
S
 
c
h
e
c
k
,
 
f
a
i
l
i
n
g
 
a
 
n
e
w
e
r
 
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
'
s
 
s
i
g
n
-
i
n
,
 
s
o
 
t
h
e
g
a
t
e
w
a
y
 
s
h
i
p
s
 
f
i
r
s
t
.
T
h
e
 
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
 
o
n
l
y
 
r
o
o
m
s
 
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
'
s
 
o
w
n
 
v
e
r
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
 
m
a
t
c
h
b
o
t
 
p
a
i
r
s
 
o
n
l
y
e
q
u
a
l
 
v
e
r
s
i
o
n
s
,
 
s
o
 
a
 
g
a
m
e
 
t
h
e
 
l
o
b
b
y
 
c
a
l
l
s
 
o
l
d
 
a
s
k
s
 
i
t
s
 
p
l
a
y
e
r
 
t
o
 
u
p
d
a
t
e
.
 
A
 
4
2
6
 
a
t
s
i
g
n
-
i
n
,
 
t
h
e
 
f
i
r
s
t
 
4
2
6
 
t
o
 
a
 
s
i
g
n
e
d
-
i
n
 
r
e
q
u
e
s
t
 
(
`
O
u
t
d
a
t
e
d
`
)
 
a
n
d
 
t
h
e
 
l
o
b
b
y
'
s
n
e
w
-
r
e
l
e
a
s
e
 
l
i
n
e
 
(
p
h
r
a
s
e
 
`
N
e
w
R
e
l
e
a
s
e
`
)
 
m
a
k
e
 
t
h
e
 
d
e
s
k
t
o
p
 
u
p
d
a
t
e
r
 
c
h
e
c
k
 
a
g
a
i
n
,
 
a
n
d
 
a
n
e
w
e
r
 
r
e
l
e
a
s
e
 
i
s
 
o
f
f
e
r
e
d
 
a
t
 
t
h
e
 
n
e
x
t
 
i
d
l
e
 
m
a
i
n
 
m
e
n
u
,
 
e
v
e
n
 
a
 
v
e
r
s
i
o
n
 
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
k
i
p
p
e
d
 
(
`
a
p
p
:
:
u
p
d
a
t
e
r
:
:
l
o
b
b
y
_
o
u
t
d
a
t
e
d
`
)
.
 
E
v
e
r
y
 
t
e
x
t
 
t
h
a
t
 
p
o
i
n
t
s
 
t
o
 
a
 
d
o
w
n
l
o
a
d
n
a
m
e
s
 
v
e
r
a
2
0
k
.
o
r
g
 
(
`
w
e
b
_
l
i
n
k
:
:
D
O
W
N
L
O
A
D
_
P
A
G
E
`
)
,
 
b
u
t
 
a
 
r
e
l
e
a
s
e
 
s
i
g
n
e
d
 
b
y
 
a
 
n
e
w
 
k
e
y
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
 
t
o
 
t
h
e
 
G
i
t
H
u
b
 
r
e
l
e
a
s
e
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
x
c
h
a
n
g
e
d
 
c
h
a
n
g
e
s
:
 
a
 
r
e
l
e
a
s
e
d
 
g
a
m
e
s
h
o
w
s
 
o
n
l
y
 
t
h
e
 
t
e
x
t
 
w
i
t
h
 
i
t
s
 
l
i
n
k
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
d
o
e
s
 
t
h
e
 
s
a
m
e
.
A
 
g
a
m
e
 
o
n
 
t
h
e
 
n
e
w
e
s
t
 
r
e
l
e
a
s
e
'
s
 
v
e
r
s
i
o
n
 
c
a
n
 
s
t
i
l
l
 
b
e
 
a
n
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
,
 
s
u
c
h
 
a
s
 
a
 
d
e
v
 
b
u
i
l
d
o
r
 
o
n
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
o
u
r
c
e
.
 
l
a
t
e
s
t
.
j
s
o
n
 
n
a
m
e
s
 
t
h
e
 
r
e
l
e
a
s
e
'
s
 
o
w
n
 
`
b
u
i
l
d
`
,
 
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
e
r
 
b
u
i
l
d
:
`
 
l
i
n
e
 
i
t
s
 
p
r
o
g
r
a
m
 
l
o
g
s
 
a
t
 
s
t
a
r
t
-
u
p
 
(
`
s
r
c
/
e
n
t
r
y
.
r
s
`
,
`
.
g
i
t
h
u
b
/
r
e
l
e
a
s
e
/
d
o
w
n
l
o
a
d
s
.
m
d
`
)
.
 
A
 
g
a
m
e
 
o
f
 
t
h
a
t
 
v
e
r
s
i
o
n
 
w
h
o
s
e
 
s
i
g
n
-
i
n
 
n
a
m
e
s
 
a
n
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
 
h
e
a
r
s
 
t
h
a
t
 
i
t
 
i
s
 
n
o
t
 
t
h
e
 
r
e
l
e
a
s
e
 
(
p
h
r
a
s
e
 
`
N
o
t
R
e
l
e
a
s
e
`
)
,
 
a
n
d
 
w
h
e
n
 
a
 
p
l
a
y
e
r
 
j
o
i
n
s
 
a
r
o
o
m
 
o
n
 
a
n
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
 
o
f
 
t
h
e
 
r
o
o
m
'
s
 
v
e
r
s
i
o
n
,
 
t
h
e
 
r
o
o
m
'
s
 
l
i
n
e
 
n
a
m
e
s
 
w
h
o
s
e
 
g
a
m
e
 
i
s
 
n
o
t
t
h
e
 
r
e
l
e
a
s
e
 
(
`
R
e
l
e
a
s
e
M
i
s
m
a
t
c
h
`
,
 
`
H
o
s
t
R
e
l
e
a
s
e
M
i
s
m
a
t
c
h
`
)
 
o
r
 
s
a
y
s
 
t
h
a
t
 
t
h
e
 
b
u
i
l
d
s
 
d
i
f
f
e
r
(
`
B
u
i
l
d
M
i
s
m
a
t
c
h
`
)
,
 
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
 
b
u
i
l
d
 
h
a
s
h
e
s
 
(
[
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
)
)
.
 
T
h
e
y
a
r
e
 
c
h
a
t
 
l
i
n
e
s
:
 
a
 
r
e
l
e
a
s
e
d
 
g
a
m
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
 
k
e
y
s
 
s
h
o
w
s
 
t
h
e
 
l
o
b
b
y
'
s
 
E
n
g
l
i
s
h
 
t
e
x
t
,
 
a
l
o
b
b
y
 
r
o
l
l
b
a
c
k
 
n
a
m
e
s
 
t
h
e
 
b
u
i
l
d
s
 
a
g
a
i
n
,
 
a
n
d
 
a
 
l
a
t
e
s
t
.
j
s
o
n
 
w
i
t
h
o
u
t
 
`
b
u
i
l
d
`
,
 
f
r
o
m
 
a
r
e
l
e
a
s
e
 
b
e
f
o
r
e
 
i
t
 
o
r
 
a
 
r
o
l
l
b
a
c
k
 
t
o
 
o
n
e
,
 
l
e
a
v
e
s
 
`
B
u
i
l
d
M
i
s
m
a
t
c
h
`
 
a
l
o
n
e
.
A
 
r
e
l
a
y
 
d
e
p
l
o
y
 
r
e
a
c
h
e
s
 
e
v
e
r
y
 
v
e
r
s
i
o
n
 
t
h
e
 
l
o
b
b
y
 
a
d
m
i
t
s
,
 
f
r
o
m
 
`
O
L
D
E
S
T
_
A
D
M
I
T
T
E
D
`
 
i
n
`
t
o
o
l
s
/
r
e
l
a
y
_
c
o
m
p
a
t
.
p
y
`
 
o
n
.
 
B
e
f
o
r
e
 
a
 
r
e
l
a
y
 
c
h
a
n
g
e
 
m
e
r
g
e
s
,
 
t
h
e
 
R
e
l
a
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
w
o
r
k
f
l
o
w
 
p
l
a
y
s
 
a
 
c
l
i
e
n
t
 
b
u
i
l
t
 
o
n
 
t
h
e
 
r
e
l
a
y
 
p
r
o
t
o
c
o
l
 
c
r
a
t
e
 
o
f
 
e
a
c
h
 
o
f
 
t
h
o
s
e
 
r
e
l
e
a
s
e
s
,
a
n
d
 
o
f
 
t
h
e
 
n
e
w
e
s
t
 
d
e
v
 
b
u
i
l
d
,
 
a
g
a
i
n
s
t
 
i
t
.
 
A
 
c
h
a
n
g
e
 
t
h
a
t
 
b
r
e
a
k
s
 
o
n
e
 
o
f
 
t
h
e
m
 
r
a
i
s
e
s
 
t
h
a
t
f
l
o
o
r
,
 
s
o
 
t
h
e
 
l
o
b
b
y
 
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
 
r
e
l
e
a
s
e
 
a
t
 
s
i
g
n
-
i
n
 
w
i
t
h
 
4
2
6
 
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
t
s
 
m
a
t
c
h
e
s
e
n
d
i
n
g
 
u
n
d
e
r
 
i
t
.
W
h
e
n
 
a
n
 
o
n
l
i
n
e
 
s
t
a
r
t
 
f
a
i
l
s
,
 
e
a
c
h
 
p
l
a
y
e
r
'
s
 
g
a
m
e
 
s
a
y
s
 
w
h
o
s
e
 
s
i
d
e
 
f
a
i
l
e
d
 
a
n
d
 
l
o
g
s
 
w
h
y
.
I
f
 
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
n
o
u
n
c
e
s
 
a
 
m
a
t
c
h
 
w
h
o
s
e
 
s
t
a
r
t
 
t
h
i
s
 
g
a
m
e
 
c
a
n
n
o
t
 
a
c
c
e
p
t
 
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
,
i
t
s
 
m
a
p
 
o
r
 
r
u
l
e
s
 
d
i
f
f
e
r
)
,
 
t
h
e
 
g
a
m
e
 
f
i
n
i
s
h
e
s
 
t
h
a
t
 
s
p
e
c
i
f
i
c
 
p
e
n
d
i
n
g
 
m
a
t
c
h
.
 
I
t
s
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
 
t
h
e
 
l
o
c
a
l
 
r
e
a
s
o
n
,
 
a
n
d
 
t
h
e
 
l
o
b
b
y
 
t
e
l
l
s
 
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
h
e
 
s
t
a
r
t
 
w
a
s
c
a
n
c
e
l
l
e
d
.
 
A
n
 
o
l
d
e
r
 
g
a
m
e
 
t
h
a
t
 
r
e
f
u
s
e
s
 
l
o
c
a
l
l
y
 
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
 
e
v
e
r
y
o
n
e
 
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
 
a
d
m
i
s
s
i
o
n
 
t
i
m
e
o
u
t
.
 
N
o
 
p
a
c
k
e
t
s
 
o
r
 
l
o
b
b
y
 
c
h
a
n
g
e
s
 
a
r
e
 
n
e
e
d
e
d
.
A
 
s
t
a
r
t
 
w
h
o
s
e
 
3
0
-
s
e
c
o
n
d
 
r
e
l
a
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
 
r
u
n
s
 
o
u
t
 
t
e
l
l
s
 
a
 
p
l
a
y
e
r
 
w
h
o
s
e
 
`
r
e
l
a
y
_
r
e
a
d
y
`
 
t
h
e
l
o
b
b
y
 
t
o
o
k
 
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
l
a
y
e
r
'
s
 
g
a
m
e
 
c
o
u
l
d
 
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
 
g
a
m
e
 
s
e
r
v
e
r
,
 
a
 
p
l
a
y
e
r
 
w
h
o
s
e
r
e
l
a
y
 
a
n
s
w
e
r
e
d
 
b
u
t
 
w
h
o
s
e
 
`
r
e
l
a
y
_
r
e
a
d
y
`
 
t
h
e
 
l
o
b
b
y
 
n
e
v
e
r
 
t
o
o
k
 
t
h
a
t
 
t
h
e
 
l
o
b
b
y
 
i
s
 
b
u
s
y
 
o
r
 
n
o
t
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
,
 
a
n
d
 
a
 
p
l
a
y
e
r
 
w
h
o
s
e
 
r
e
l
a
y
 
n
e
v
e
r
 
a
n
s
w
e
r
e
d
 
t
h
a
t
 
t
h
e
i
r
 
o
w
n
 
g
a
m
e
 
c
o
u
l
d
 
n
o
t
 
r
e
a
c
h
i
t
 
a
n
d
 
t
h
a
t
 
a
 
f
i
r
e
w
a
l
l
 
m
a
y
 
b
l
o
c
k
 
U
D
P
;
 
o
n
e
 
t
h
a
t
 
r
u
n
s
 
o
u
t
 
i
n
 
t
h
e
 
l
a
t
e
n
c
y
 
c
h
e
c
k
 
a
f
t
e
r
 
i
t
 
s
a
y
s
a
 
p
l
a
y
e
r
'
s
 
g
a
m
e
 
c
o
u
l
d
 
n
o
t
 
f
i
n
i
s
h
 
c
h
e
c
k
i
n
g
 
i
t
s
 
c
o
n
n
e
c
t
i
o
n
.
 
T
h
e
 
l
o
b
b
y
'
s
 
`
s
t
a
r
t
_
r
e
j
e
c
t
e
d
`
r
e
a
s
o
n
s
 
(
a
 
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
,
 
c
a
n
c
e
l
l
e
d
,
 
c
o
u
l
d
 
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
 
r
e
l
a
y
 
o
r
 
c
o
u
l
d
 
n
o
t
 
f
i
n
i
s
h
 
t
h
e
l
a
t
e
n
c
y
 
c
h
e
c
k
)
 
s
h
o
w
 
a
s
 
t
h
e
i
r
 
o
w
n
 
l
i
n
e
s
 
(
[
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
)
)
;
 
a
n
y
 
o
t
h
e
r
r
e
a
s
o
n
 
k
e
e
p
s
 
t
h
e
 
g
e
n
e
r
a
l
 
l
i
n
e
.
 
A
 
s
t
a
r
t
 
t
h
a
t
 
t
i
m
e
s
 
o
u
t
 
c
o
n
n
e
c
t
i
n
g
 
a
l
s
o
 
n
a
m
e
s
,
 
i
n
`
s
t
a
r
t
_
r
e
j
e
c
t
e
d
`
'
s
 
o
p
t
i
o
n
a
l
 
`
p
h
r
a
s
e
s
`
,
 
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
 
w
h
o
s
e
 
g
a
m
e
s
 
n
e
v
e
r
 
s
e
n
t
 
`
r
e
l
a
y
_
r
e
a
d
y
`
,
s
o
 
e
v
e
r
y
 
p
l
a
y
e
r
 
r
e
a
d
s
 
t
h
e
 
s
a
m
e
 
n
a
m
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
i
r
 
l
i
n
e
.
 
A
 
f
a
i
l
e
d
 
s
t
a
r
t
 
l
e
a
v
e
s
 
t
h
e
 
r
o
o
m
 
a
n
d
i
t
s
 
c
h
a
t
,
 
s
o
 
t
h
e
 
g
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
 
l
i
n
e
 
f
o
r
 
t
h
e
 
c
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
 
l
a
n
d
s
 
i
n
 
n
e
x
t
.
 
R
e
l
e
a
s
e
d
 
g
a
m
e
s
r
e
a
d
 
o
n
l
y
 
`
m
e
s
s
a
g
e
`
 
a
n
d
 
s
h
o
w
 
t
h
e
i
r
 
e
a
r
l
i
e
r
 
l
i
n
e
,
 
a
n
d
 
a
 
l
o
b
b
y
 
r
o
l
l
e
d
 
b
a
c
k
 
t
o
 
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
e
n
d
s
 
n
o
 
n
a
m
e
s
,
 
s
o
 
c
u
r
r
e
n
t
 
g
a
m
e
s
 
s
h
o
w
 
t
h
e
i
r
 
o
w
n
 
l
i
n
e
 
a
l
o
n
e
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
 
n
e
w
 
t
r
a
v
e
l
s
.
I
n
 
n
e
t
w
o
r
k
 
g
a
m
e
s
,
 
t
h
e
 
t
r
i
g
g
e
r
 
a
c
t
i
o
n
s
 
t
h
a
t
 
o
n
l
y
 
p
l
a
y
 
a
u
d
i
o
 
(
1
9
,
 
2
0
,
 
2
1
,
 
9
8
 
a
n
d
 
9
9
)
k
e
e
p
 
t
h
e
 
m
a
p
'
s
 
s
o
u
n
d
,
 
E
V
A
 
o
r
 
t
h
e
m
e
 
n
a
m
e
,
 
o
r
 
i
t
s
 
n
u
m
e
r
i
c
 
s
o
u
n
d
 
s
l
o
t
,
 
u
n
t
i
l
 
t
h
e
 
l
o
c
a
l
a
u
d
i
o
 
o
w
n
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
 
i
t
;
 
o
f
f
l
i
n
e
 
g
a
m
e
s
 
s
t
i
l
l
 
r
e
s
o
l
v
e
 
i
t
 
w
h
e
n
 
t
h
e
 
m
a
p
 
l
o
a
d
s
.
 
A
 
p
l
a
y
e
r
w
h
o
s
e
 
s
o
u
n
d
,
 
E
V
A
 
o
r
 
m
u
s
i
c
 
c
a
t
a
l
o
g
 
l
a
c
k
s
 
t
h
a
t
 
e
n
t
r
y
 
t
h
e
r
e
f
o
r
e
 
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
 
t
h
e
 
s
a
m
e
w
o
r
l
d
 
a
s
 
t
h
e
 
o
t
h
e
r
s
,
 
a
n
d
 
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
 
a
c
t
i
o
n
-
9
9
 
c
u
s
t
o
m
 
s
o
u
n
d
 
k
e
e
p
s
 
t
h
e
 
s
a
m
e
 
s
c
h
e
d
u
l
e
.
T
h
a
t
 
c
u
e
 
i
s
 
s
i
l
e
n
t
 
f
o
r
 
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
.
 
O
n
 
a
n
 
a
c
t
i
o
n
-
9
9
 
o
b
j
e
c
t
 
i
t
 
a
l
s
o
 
s
t
o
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
p
r
e
v
i
o
u
s
 
c
u
s
t
o
m
 
s
o
u
n
d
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
 
g
a
m
e
 
d
o
e
s
 
t
h
e
 
s
a
m
e
 
f
o
r
 
a
 
m
i
s
s
i
n
g
 
s
l
o
t
,
 
b
u
t
 
f
o
r
 
a
n
a
m
e
 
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
 
c
a
t
a
l
o
g
 
l
a
c
k
s
 
i
t
 
l
e
t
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
 
s
o
u
n
d
 
p
l
a
y
 
o
u
t
.
O
t
h
e
r
 
a
c
t
i
o
n
s
 
t
h
a
t
 
u
s
e
 
a
n
 
a
u
d
i
o
-
c
a
t
a
l
o
g
 
o
r
d
i
n
a
l
 
a
s
 
a
 
n
u
m
b
e
r
 
(
s
u
c
h
 
a
s
 
a
 
t
i
m
e
r
 
w
i
t
h
 
a
s
o
u
n
d
-
n
a
m
e
 
p
a
r
a
m
e
t
e
r
)
 
s
t
i
l
l
 
r
e
t
a
i
n
 
a
n
d
 
h
a
s
h
 
t
h
a
t
 
n
u
m
b
e
r
,
 
s
o
 
r
e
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
s
 
a
r
e
 
r
e
f
u
s
e
d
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
 
m
e
s
s
a
g
e
s
:
 
o
l
d
e
r
 
b
u
i
l
d
s
 
a
r
e
r
e
f
u
s
e
d
 
b
y
 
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
 
b
u
i
l
d
 
c
h
e
c
k
.
 
S
a
v
e
d
 
c
u
s
t
o
m
 
s
o
u
n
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
s
 
u
s
e
 
a
 
n
e
w
 
a
u
t
o
m
a
t
i
c
s
n
a
p
s
h
o
t
 
l
a
y
o
u
t
;
 
o
l
d
e
r
 
l
a
y
o
u
t
s
 
a
r
e
 
r
e
f
u
s
e
d
.
 
A
 
r
o
l
l
b
a
c
k
 
u
s
e
s
 
i
t
s
 
e
a
r
l
i
e
r
 
a
u
d
i
o
 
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
a
n
d
 
s
a
v
e
 
l
a
y
o
u
t
.
T
h
e
 
m
o
d
e
r
n
 
o
n
l
i
n
e
 
l
o
b
b
y
 
s
h
o
w
s
 
t
h
e
 
r
o
o
m
 
t
i
t
l
e
,
 
i
t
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
 
t
e
a
m
 
f
o
r
m
a
t
 
a
n
d
t
h
e
 
m
a
p
 
n
a
m
e
,
 
s
e
p
a
r
a
t
e
d
 
b
y
 
`
 
-
 
`
.
 
A
 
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
 
u
s
e
s
 
t
h
e
 
t
e
a
m
s
 
i
t
 
s
t
a
r
t
e
d
w
i
t
h
.
 
F
o
r
 
e
x
a
m
p
l
e
,
 
t
w
o
 
t
e
a
m
s
 
o
f
 
f
o
u
r
 
o
n
 
H
e
c
k
 
F
r
e
e
z
e
s
 
O
v
e
r
 
c
a
n
 
a
p
p
e
a
r
 
a
s
`
F
r
i
d
a
y
 
N
i
g
h
t
 
-
 
4
v
4
 
-
 
H
e
c
k
 
F
r
e
e
z
e
s
 
O
v
e
r
`
.
 
W
h
i
l
e
 
t
h
e
 
h
o
s
t
 
i
s
 
s
t
i
l
l
 
s
e
a
t
i
n
g
p
l
a
y
e
r
s
,
 
t
h
e
 
f
o
r
m
a
t
 
c
a
n
 
r
e
a
d
 
“
T
e
a
m
s
 
f
o
r
m
i
n
g
”
.
 
A
 
r
o
o
m
'
s
 
c
a
p
a
c
i
t
y
 
i
n
c
l
u
d
e
s
s
p
e
c
t
a
t
o
r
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
 
d
e
t
e
r
m
i
n
e
 
t
e
a
m
 
s
i
z
e
.
 
H
o
v
e
r
i
n
g
 
o
r
 
s
e
l
e
c
t
i
n
g
 
a
 
r
o
w
s
h
o
w
s
 
i
t
s
 
d
e
t
a
i
l
s
 
b
e
l
o
w
 
t
h
e
 
s
c
r
o
l
l
a
b
l
e
 
l
i
s
t
.
 
T
h
e
y
 
d
i
s
t
i
n
g
u
i
s
h
 
s
e
a
t
e
d
s
p
e
c
t
a
t
o
r
s
 
f
r
o
m
 
p
e
o
p
l
e
 
w
a
t
c
h
i
n
g
 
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
 
r
e
l
a
y
.
 
L
a
r
g
e
 
l
i
n
e
u
p
s
 
k
e
e
p
 
t
h
e
f
u
l
l
 
m
a
t
c
h
u
p
 
i
n
 
t
h
e
 
t
i
t
l
e
 
a
n
d
 
s
h
o
w
 
t
h
e
 
n
u
m
b
e
r
 
o
f
 
t
e
a
m
s
 
i
n
 
t
h
e
 
d
e
t
a
i
l
s
.
 
S
e
e
 
t
h
e
 
[
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
#
r
o
o
m
-
l
i
s
t
-
s
u
m
m
a
r
i
e
s
)
.
T
h
e
 
o
n
l
i
n
e
 
l
o
b
b
y
 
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
 
g
a
m
e
 
l
i
s
t
,
 
a
n
d
 
t
h
e
 
m
a
t
c
h
e
s
 
t
o
 
w
a
t
c
h
 
w
i
t
h
 
i
t
,
 
e
v
e
r
y
5
 
s
e
c
o
n
d
s
 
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
 
f
r
o
n
t
 
w
i
n
d
o
w
,
 
s
o
 
a
 
g
a
m
e
 
s
o
m
e
o
n
e
 
c
r
e
a
t
e
s
 
s
h
o
w
s
 
u
p
 
w
i
t
h
i
n
t
h
a
t
;
 
g
a
m
e
m
d
'
s
 
l
o
b
b
y
 
a
s
k
e
d
 
e
v
e
r
y
 
3
0
 
(
`
S
e
t
T
i
m
e
r
(
0
,
 
3
0
0
0
0
)
`
)
.
 
R
e
f
r
e
s
h
 
s
t
i
l
l
 
a
s
k
s
 
a
t
o
n
c
e
,
 
a
n
d
 
t
h
e
 
l
o
b
b
i
e
s
 
l
i
s
t
 
k
e
e
p
s
 
i
t
s
 
5
3
 
s
e
c
o
n
d
s
.
 
A
 
l
o
b
b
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
n
s
w
e
r
i
n
g
 
t
h
e
 
l
i
s
t
s
a
y
s
 
s
o
 
o
n
c
e
 
u
n
t
i
l
 
a
 
l
i
s
t
 
a
r
r
i
v
e
s
 
a
g
a
i
n
.
 
N
o
 
r
e
q
u
e
s
t
 
o
r
 
r
e
p
l
y
 
c
h
a
n
g
e
s
:
 
a
n
 
o
l
d
e
r
g
a
m
e
 
k
e
e
p
s
 
a
s
k
i
n
g
 
e
v
e
r
y
 
3
0
 
s
e
c
o
n
d
s
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
r
e
s
t
o
r
e
s
 
t
h
a
t
.
T
h
e
 
w
a
t
c
h
 
l
i
s
t
 
k
e
e
p
s
 
i
t
s
 
l
a
s
t
 
r
o
w
s
 
w
h
e
n
 
a
 
r
e
f
r
e
s
h
 
f
a
i
l
s
.
 
T
h
e
 
l
o
b
b
y
 
c
h
a
t
 
s
a
y
s
 
o
n
c
e
t
h
a
t
 
t
h
e
 
w
a
t
c
h
 
l
i
s
t
 
c
o
u
l
d
 
n
o
t
 
r
e
f
r
e
s
h
,
 
a
n
d
 
a
g
a
i
n
 
w
h
e
n
 
a
 
w
a
t
c
h
-
l
i
s
t
 
r
e
f
r
e
s
h
s
u
c
c
e
e
d
s
.
 
A
 
r
o
o
m
-
l
i
s
t
 
r
e
p
l
y
 
c
a
n
n
o
t
 
c
l
e
a
r
 
t
h
a
t
 
w
a
r
n
i
n
g
.
 
A
 
l
o
b
b
y
 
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
w
a
t
c
h
i
n
g
 
s
t
i
l
l
 
a
n
s
w
e
r
s
 
4
0
4
 
a
n
d
 
l
e
a
v
e
s
 
a
n
 
e
m
p
t
y
 
w
a
t
c
h
 
l
i
s
t
.
 
O
l
d
e
r
 
g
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
 
p
r
e
v
i
o
u
s
 
r
e
f
r
e
s
h
 
m
e
s
s
a
g
e
s
.

A spent rate budget refuses one request with 429 `rate_limited` and the wait
until the budget refills, not the session. The client waits that long, asks
again, and its player stays in the room; after a few refusals in a row the
player hears once that the lobby is limiting this connection. A released game
counts the same refusal as a failed poll, so in a mixed room the older client
may end its own session while the newer one waits, and the room itself keeps
its rules. After a lobby rollback a refusal that names no `rate_limited` code
is answered as it was before, and a lobby that names no wait leaves the client
with its own short wait.

A match whose event history expired is recovered from the lobby
([lobby protocol](lobby-protocol.md)). A recovery that does not reach the
lobby does not leave the room waiting for one that will not come: the client
asks again within seconds, tells its player that the lobby is not answering,
and counts the run like any other unanswered poll.
T
h
e
 
o
n
l
i
n
e
 
l
o
b
b
y
'
s
 
O
p
t
i
o
n
s
 
p
a
g
e
 
h
a
s
 
a
 
T
r
a
n
s
l
a
t
e
 
C
h
a
t
 
I
n
t
o
 
l
i
s
t
:
 
O
f
f
,
 
o
r
 
o
n
e
 
o
f
 
1
4
l
a
n
g
u
a
g
e
s
,
 
s
a
v
e
d
 
a
s
 
`
[
V
E
R
A
]
 
T
r
a
n
s
l
a
t
e
C
h
a
t
=
`
,
 
a
n
d
 
u
n
d
e
r
 
i
t
 
a
 
T
r
a
n
s
l
a
t
e
 
i
n
 
M
a
t
c
h
e
s
 
b
o
x
,
 
o
n
b
y
 
d
e
f
a
u
l
t
 
a
n
d
 
s
a
v
e
d
 
a
s
 
`
[
V
E
R
A
]
 
T
r
a
n
s
l
a
t
e
M
a
t
c
h
e
s
=
`
.
 
W
i
t
h
 
a
 
l
a
n
g
u
a
g
e
 
c
h
o
s
e
n
,
 
o
t
h
e
r
p
l
a
y
e
r
s
'
 
c
h
a
t
 
i
n
 
t
h
e
 
l
o
b
b
y
,
 
g
a
m
e
 
r
o
o
m
s
,
 
p
r
i
v
a
t
e
 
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
,
 
w
i
t
h
 
t
h
e
 
b
o
x
 
t
i
c
k
e
d
,
m
a
t
c
h
e
s
 
i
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
 
l
o
b
b
y
'
s
 
t
r
a
n
s
l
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
 
w
h
e
n
 
i
t
 
n
e
e
d
s
 
i
t
:
 
f
o
r
 
a
 
L
a
t
i
n
-
s
c
r
i
p
t
l
a
n
g
u
a
g
e
 
a
 
l
i
n
e
 
w
i
t
h
 
a
n
y
 
l
e
t
t
e
r
 
o
u
t
s
i
d
e
 
i
t
,
 
f
o
r
 
a
n
y
 
o
t
h
e
r
 
l
a
n
g
u
a
g
e
 
a
 
l
i
n
e
 
w
i
t
h
 
n
o
n
e
 
o
f
i
t
s
 
l
e
t
t
e
r
s
.
 
A
 
r
e
a
d
e
r
 
w
h
o
s
e
 
s
c
r
i
p
t
 
a
n
o
t
h
e
r
 
l
i
s
t
e
d
 
l
a
n
g
u
a
g
e
 
s
h
a
r
e
s
,
 
E
n
g
l
i
s
h
 
r
e
a
d
e
r
s
e
x
c
e
p
t
e
d
,
 
a
l
s
o
 
s
e
n
d
s
 
t
h
e
 
l
i
n
e
s
 
i
n
 
t
h
a
t
 
s
c
r
i
p
t
,
 
s
i
n
c
e
 
t
h
e
y
 
m
a
y
 
b
e
 
a
n
o
t
h
e
r
 
l
a
n
g
u
a
g
e
.
 
T
h
e
l
o
b
b
y
'
s
 
o
w
n
 
l
i
n
e
s
 
t
h
a
t
 
V
E
R
A
 
s
h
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
i
r
 
p
h
r
a
s
e
s
 
i
n
 
t
h
e
 
c
h
o
s
e
n
 
l
a
n
g
u
a
g
e
 
a
r
e
 
n
o
t
 
s
e
n
t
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
 
s
t
a
y
s
;
 
i
t
s
 
t
r
a
n
s
l
a
t
i
o
n
 
f
o
l
l
o
w
s
 
a
s
 
a
 
l
i
n
e
 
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
 
s
e
n
d
e
r
 
m
a
r
k
e
d
 
`
»
`
,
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
 
s
e
r
v
i
c
e
'
s
 
b
r
a
c
k
e
t
e
d
 
n
o
t
e
 
n
a
m
i
n
g
 
t
h
e
 
s
o
u
r
c
e
 
l
a
n
g
u
a
g
e
,
 
u
n
l
e
s
s
 
i
t
 
o
n
l
y
 
r
e
p
e
a
t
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
,
 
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
 
s
a
y
s
 
i
t
 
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
 
i
n
 
t
h
e
 
c
h
o
s
e
n
 
l
a
n
g
u
a
g
e
,
 
o
r
 
t
h
e
 
p
l
a
y
e
r
 
c
h
o
s
e
a
n
o
t
h
e
r
 
l
a
n
g
u
a
g
e
 
w
h
i
l
e
 
i
t
 
w
a
s
 
a
s
k
e
d
.
T
h
e
 
a
p
p
 
s
e
r
v
i
c
e
s
 
r
e
l
i
a
b
l
e
 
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
 
i
n
t
e
r
m
e
d
i
a
t
e
 
p
r
o
g
r
e
s
s
 
w
h
i
l
e
 
l
o
a
d
i
n
g
,
 
a
n
d
c
o
n
t
i
n
u
e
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
r
a
n
s
p
o
r
t
 
d
u
r
i
n
g
 
f
r
a
m
e
 
w
a
i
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
 
u
s
e
s
 
t
h
e
 
s
a
m
e
O
u
t
L
i
s
t
/
D
o
L
i
s
t
 
o
w
n
e
r
s
 
a
s
 
o
f
f
l
i
n
e
 
p
l
a
y
;
 
t
h
e
 
t
r
a
n
s
p
o
r
t
 
d
o
e
s
 
n
o
t
 
o
w
n
 
a
 
s
e
c
o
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
 
c
o
m
m
a
n
d
 
q
u
e
u
e
.
O
n
l
i
n
e
 
g
a
m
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
 
w
i
t
h
 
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
 
h
u
m
a
n
 
u
s
e
 
l
o
c
a
l
 
c
o
m
m
a
n
d
 
s
c
h
e
d
u
l
i
n
g
:
 
c
o
m
m
a
n
d
s
r
u
n
 
a
t
 
t
h
e
 
n
e
x
t
 
d
i
s
p
a
t
c
h
 
o
p
p
o
r
t
u
n
i
t
y
 
w
i
t
h
o
u
t
 
a
 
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
 
l
e
a
d
-
t
i
m
e
 
b
u
f
f
e
r
.
 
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
 
s
t
i
l
l
 
p
r
i
m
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
 
G
a
m
e
-
s
p
e
e
d
 
a
n
d
 
C
P
U
t
i
m
i
n
g
 
c
o
n
t
i
n
u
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
 
s
a
m
e
 
t
i
m
i
n
g
 
o
w
n
e
r
.
 
G
a
m
e
s
 
o
r
i
g
i
n
a
l
l
y
 
a
d
m
i
t
t
e
d
 
w
i
t
h
m
u
l
t
i
p
l
e
 
h
u
m
a
n
 
s
o
u
r
c
e
s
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
b
s
e
r
v
e
r
s
,
 
r
e
t
a
i
n
 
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
 
s
c
h
e
d
u
l
i
n
g
 
e
v
e
n
a
f
t
e
r
 
o
t
h
e
r
 
p
l
a
y
e
r
s
 
l
e
a
v
e
.
 
A
I
 
p
l
a
y
e
r
s
 
n
e
v
e
r
 
a
c
q
u
i
r
e
 
n
e
t
w
o
r
k
 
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
 
O
n
e
e
x
c
e
p
t
i
o
n
:
 
o
n
e
 
p
e
r
s
o
n
 
w
h
o
 
w
a
t
c
h
e
s
 
A
I
 
p
l
a
y
 
i
n
 
a
 
r
o
o
m
 
o
t
h
e
r
s
 
m
a
y
 
w
a
t
c
h
 
p
l
a
y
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
 
r
e
l
a
y
,
 
s
o
 
t
h
a
t
 
i
t
s
 
m
a
t
c
h
 
c
a
n
 
b
e
 
w
a
t
c
h
e
d
.
 
T
h
e
 
l
o
b
b
y
 
m
a
r
k
s
 
t
h
a
t
 
m
a
t
c
h
'
s
c
e
r
t
i
f
i
c
a
t
e
 
(
`
O
r
d
e
r
i
n
g
C
e
r
t
i
f
i
c
a
t
e
:
:
o
r
d
e
r
e
d
_
a
l
o
n
e
`
,
 
[
W
a
t
c
h
i
n
g
]
(
#
w
a
t
c
h
i
n
g
)
)
,
 
a
n
d
 
t
h
e
r
e
l
a
y
 
o
r
d
e
r
s
 
a
 
o
n
e
-
s
o
u
r
c
e
 
m
a
t
c
h
 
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
a
t
 
m
a
r
k
.
O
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
e
s
 
w
i
t
h
 
t
w
o
 
o
r
 
m
o
r
e
 
h
u
m
a
n
 
s
o
u
r
c
e
s
,
 
o
r
 
o
n
e
 
t
h
e
 
l
o
b
b
y
 
m
a
r
k
e
d
,
 
u
s
e
 
a
l
o
b
b
y
-
c
e
r
t
i
f
i
e
d
 
r
e
l
a
y
 
c
l
o
c
k
a
n
d
 
o
n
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
 
r
e
l
a
y
 
c
o
m
m
a
n
d
 
s
t
r
e
a
m
.
 
E
v
e
r
y
 
o
r
i
g
i
n
a
l
l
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
i
e
n
t
 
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
 
l
o
a
d
i
n
g
 
m
u
s
t
 
a
g
r
e
e
 
t
o
 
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
,
 
i
t
s
 
b
u
i
l
d
,
 
i
t
s
 
r
u
l
e
s
(
`
a
g
r
e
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
a
l
`
)
 
a
n
d
 
w
h
a
t
 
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
 
r
e
a
d
s
 
f
r
o
m
 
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
o
d
e
l
 
f
i
l
e
s
(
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
)
 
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
 
A
 
p
l
a
y
e
r
 
w
h
o
n
e
v
e
r
 
f
i
n
i
s
h
e
s
 
l
o
a
d
i
n
g
 
l
e
a
v
e
s
 
i
n
 
t
h
e
 
f
i
r
s
t
 
f
r
a
m
e
 
o
n
c
e
 
s
i
l
e
n
t
 
f
o
r
 
6
0
 
s
e
c
o
n
d
s
,
 
o
r
 
3
m
i
n
u
t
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
 
f
i
r
s
t
 
c
l
i
e
n
t
 
w
a
s
 
r
e
a
d
y
;
 
t
h
e
 
n
a
t
i
v
e
 
l
o
a
d
i
n
g
 
t
i
m
e
o
u
t
 
l
e
a
v
e
s
 
t
h
a
t
d
e
p
a
r
t
u
r
e
 
t
o
 
t
h
e
 
r
e
l
a
y
.
 
A
 
m
a
t
c
h
 
s
p
r
e
a
d
 
o
v
e
r
 
s
e
v
e
r
a
l
 
r
e
l
a
y
s
 
i
s
 
c
a
n
c
e
l
l
e
d
 
i
n
s
t
e
a
d
.
A
t
 
e
a
c
h
 
r
e
l
a
y
,
 
a
 
l
o
a
d
i
n
g
 
p
l
a
y
e
r
'
s
 
R
e
a
d
y
 
m
u
s
t
 
a
g
r
e
e
 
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
s
t
 
p
l
a
y
e
r
'
s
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
 
a
n
d
 
s
i
g
n
e
d
 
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
 
i
n
c
l
u
d
i
n
g
 
p
a
c
i
n
g
.
 
O
n
l
y
 
c
e
r
t
i
f
i
c
a
t
e
e
x
p
i
r
y
 
m
a
y
 
c
h
a
n
g
e
 
o
n
 
r
e
n
e
w
a
l
.
 
I
f
 
t
h
e
s
e
 
c
h
e
c
k
s
 
f
a
i
l
,
 
o
r
 
r
e
a
d
y
 
p
l
a
y
e
r
s
 
o
n
d
i
f
f
e
r
e
n
t
 
r
e
l
a
y
s
 
r
e
p
o
r
t
 
d
i
f
f
e
r
e
n
t
 
w
o
r
l
d
s
,
 
t
h
e
 
r
e
l
a
y
 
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
 
s
t
a
r
t
 
f
o
r
e
v
e
r
y
o
n
e
 
a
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
 
e
x
i
s
t
i
n
g
 
a
g
r
e
e
m
e
n
t
-
m
i
s
m
a
t
c
h
 
e
r
r
o
r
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
e
l
a
y
s
 
o
f
 
s
u
c
h
 
a
 
m
a
t
c
h
 
c
a
n
c
e
l
 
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
 
c
o
o
r
d
i
n
a
t
o
r
,
 
s
o
 
t
h
e
i
r
p
l
a
y
e
r
s
 
m
a
y
 
s
e
e
 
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
 
c
a
n
c
e
l
l
a
t
i
o
n
.
 
A
 
r
e
l
a
y
 
w
h
o
s
e
 
p
l
a
y
e
r
s
 
h
a
v
e
 
n
o
t
 
s
e
n
t
R
e
a
d
y
 
i
s
 
s
t
i
l
l
 
l
o
a
d
i
n
g
,
 
n
o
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
.
 
T
h
e
 
r
e
f
u
s
a
l
 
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
 
t
o
 
r
e
t
r
i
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
 
e
m
p
t
y
 
m
a
t
c
h
 
j
o
u
r
n
a
l
 
i
s
 
r
e
m
o
v
e
d
.
 
N
o
 
c
l
i
e
n
t
 
o
r
 
r
e
l
a
y
 
p
a
c
k
e
t
 
c
h
a
n
g
e
s
.
G
a
m
e
s
 
f
r
o
m
 
0
.
2
.
9
 
n
a
m
e
 
t
h
e
 
s
t
a
r
t
 
m
i
s
m
a
t
c
h
;
 
0
.
2
.
7
 
a
n
d
 
0
.
2
.
8
,
 
t
h
e
 
o
l
d
e
s
t
 
t
h
e
 
l
o
b
b
y
a
d
m
i
t
s
,
 
s
h
o
w
 
a
 
c
o
n
n
e
c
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
.
 
E
v
e
r
y
 
r
e
l
a
y
 
i
s
 
d
e
p
l
o
y
e
d
 
a
n
d
 
r
o
l
l
e
d
 
b
a
c
k
 
a
t
o
n
c
e
 
(
`
s
e
r
v
i
c
e
s
/
r
e
l
a
y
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
`
)
.
 
A
 
r
o
l
l
e
d
-
b
a
c
k
 
r
e
l
a
y
 
a
g
a
i
n
 
r
e
f
u
s
e
s
 
o
n
l
y
 
t
h
e
l
a
t
e
r
 
p
l
a
y
e
r
'
s
 
R
e
a
d
y
:
 
t
h
e
 
o
t
h
e
r
s
 
w
a
i
t
 
u
n
t
i
l
 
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
 
l
e
a
v
e
s
,
 
w
h
i
c
h
 
c
a
n
c
e
l
s
t
h
e
 
s
t
a
r
t
,
 
o
r
 
f
o
r
 
u
p
 
t
o
 
3
 
m
i
n
u
t
e
s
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
 
w
i
t
h
o
u
t
 
i
t
 
(
a
 
m
a
t
c
h
 
o
n
 
s
e
v
e
r
a
l
r
e
l
a
y
s
 
i
s
 
c
a
n
c
e
l
l
e
d
 
i
n
s
t
e
a
d
)
.
D
e
p
l
o
y
i
n
g
 
t
h
e
 
r
e
l
a
y
 
c
h
a
n
g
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
 
p
u
b
l
i
s
h
i
n
g
 
a
 
n
e
w
 
g
a
m
e
 
b
u
i
l
d
.
A
 
r
e
l
a
y
 
k
e
e
p
s
 
a
 
s
t
a
r
t
u
p
 
c
l
o
s
e
d
 
f
o
r
 
2
4
 
h
o
u
r
s
 
a
f
t
e
r
 
i
t
 
w
a
s
 
c
a
n
c
e
l
l
e
d
 
b
e
f
o
r
e
 
a
n
y
 
R
e
a
d
y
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
 
r
e
l
a
y
,
 
o
r
 
a
f
t
e
r
 
t
h
e
 
r
e
l
a
y
 
c
l
e
a
n
e
d
 
u
p
 
i
t
s
 
m
a
t
c
h
,
 
e
v
e
n
 
o
n
c
e
 
i
t
s
 
r
o
o
m
 
i
s
g
o
n
e
:
 
a
 
p
l
a
y
e
r
 
w
h
o
 
a
r
r
i
v
e
s
 
l
a
t
e
r
 
g
e
t
s
 
t
h
e
 
c
a
n
c
e
l
l
e
d
-
s
t
a
r
t
 
m
e
s
s
a
g
e
 
(
0
.
2
.
7
 
a
n
d
 
0
.
2
.
8
,
a
 
g
a
m
e
 
s
e
r
v
e
r
 
f
a
i
l
u
r
e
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
 
s
t
a
r
t
i
n
g
 
a
l
o
n
e
.
 
W
h
i
l
e
 
t
h
a
t
 
r
o
o
m
 
r
e
m
a
i
n
s
,
 
e
a
c
h
r
e
l
a
y
 
o
f
 
a
 
m
a
t
c
h
 
o
n
 
s
e
v
e
r
a
l
 
r
e
l
a
y
s
 
t
e
l
l
s
 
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
h
e
 
s
t
a
r
t
u
p
 
i
s
 
c
a
n
c
e
l
l
e
d
;
 
o
n
c
e
i
t
 
i
s
 
g
o
n
e
,
 
a
n
o
t
h
e
r
 
r
e
l
a
y
 
w
h
o
s
e
 
p
l
a
y
e
r
s
 
a
r
r
i
v
e
 
l
a
t
e
r
 
c
a
n
c
e
l
s
 
a
t
 
i
t
s
 
3
-
m
i
n
u
t
e
l
o
a
d
i
n
g
 
l
i
m
i
t
.
R
e
l
a
y
s
 
o
f
 
o
n
e
 
m
a
t
c
h
 
m
u
s
t
 
a
l
s
o
 
s
p
e
a
k
 
o
n
e
 
r
e
l
a
y
-
t
o
-
r
e
l
a
y
 
l
i
n
k
 
v
e
r
s
i
o
n
:
 
a
 
r
e
l
a
y
t
h
a
t
 
h
e
a
r
s
 
a
n
o
t
h
e
r
 
v
e
r
s
i
o
n
 
c
a
n
c
e
l
s
 
t
h
e
 
s
t
a
r
t
u
p
 
a
t
 
o
n
c
e
,
 
a
n
d
 
o
n
e
 
t
o
o
 
o
l
d
 
t
o
 
k
n
o
w
t
h
i
s
 
c
a
n
c
e
l
s
 
a
t
 
i
t
s
 
l
o
a
d
i
n
g
 
l
i
m
i
t
,
 
s
o
 
p
l
a
y
e
r
s
 
g
e
t
 
t
h
e
 
c
a
n
c
e
l
l
e
d
-
s
t
a
r
t
 
m
e
s
s
a
g
e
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
 
f
r
o
z
e
n
 
m
a
t
c
h
.
 
G
a
m
e
 
a
n
d
 
l
o
b
b
y
 
t
r
a
f
f
i
c
 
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
.
T
h
e
 
b
u
i
l
d
 
a
n
d
 
r
u
l
e
s
 
r
i
d
e
 
i
n
 
t
h
e
 
s
a
m
e
 
3
2
-
b
y
t
e
 
s
t
a
r
t
 
i
d
e
n
t
i
t
y
 
t
h
e
 
r
e
l
a
y
 
a
l
r
e
a
d
y
c
o
m
p
a
r
e
s
 
(
`
S
t
a
r
t
u
p
A
g
r
e
e
m
e
n
t
`
)
,
 
a
n
d
 
a
 
m
a
t
c
h
 
t
h
a
t
 
n
e
v
e
r
 
s
t
a
r
t
e
d
 
r
e
p
o
r
t
s
 
t
h
e
m
 
a
s
 
i
t
s
`
b
u
i
l
d
`
 
a
n
d
 
`
r
u
l
e
s
`
 
s
t
a
r
t
 
p
a
r
t
s
.
 
A
 
l
o
b
b
y
 
r
o
o
m
 
r
e
f
u
s
e
d
 
a
n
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
 
o
r
 
o
t
h
e
r
 
r
u
l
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
 
s
t
a
r
t
,
 
s
o
 
o
n
l
y
 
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
 
r
e
l
a
y
 
m
a
t
c
h
 
(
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
`
)
 
m
e
e
t
s
 
t
h
e
 
n
e
w
r
e
f
u
s
a
l
:
 
o
n
e
 
w
h
o
s
e
 
p
l
a
y
e
r
s
 
r
u
n
 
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
 
o
r
 
r
u
l
e
s
,
 
w
h
i
c
h
 
u
s
e
d
 
t
o
 
s
t
a
r
t
 
a
n
d
 
c
o
u
l
d
d
e
s
y
n
c
 
l
a
t
e
r
,
 
i
s
 
n
o
w
 
r
e
f
u
s
e
d
 
a
t
 
i
t
s
 
s
t
a
r
t
 
l
i
k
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
 
w
o
r
l
d
,
 
a
 
r
e
l
e
a
s
e
d
 
g
a
m
e
f
a
c
i
n
g
 
t
h
i
s
 
o
n
e
 
i
n
c
l
u
d
e
d
.
 
I
t
s
 
b
o
x
 
(
`
V
E
R
A
:
M
a
t
c
h
S
t
a
r
t
M
i
s
m
a
t
c
h
`
)
 
n
a
m
e
s
 
t
h
e
 
v
e
r
s
i
o
n
 
a
n
d
f
i
l
e
s
 
a
n
d
,
 
f
o
r
 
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
 
m
a
t
c
h
,
 
T
e
r
r
a
i
n
 
D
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
 
a
n
d
 
t
h
e
 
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
.
P
l
a
y
e
r
s
 
o
f
 
o
n
e
 
b
u
i
l
d
 
a
g
r
e
e
 
a
s
 
b
e
f
o
r
e
,
 
a
l
s
o
 
a
f
t
e
r
 
a
 
r
o
l
l
b
a
c
k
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
 
n
e
w
 
i
s
e
x
c
h
a
n
g
e
d
.
T
h
e
 
s
a
m
e
 
i
d
e
n
t
i
t
y
 
c
a
r
r
i
e
s
 
w
h
a
t
 
e
a
c
h
 
g
a
m
e
'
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
 
t
o
o
k
 
f
r
o
m
 
t
h
e
 
c
o
n
t
e
n
t
s
 
o
f
 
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
o
d
e
l
 
f
i
l
e
s
 
(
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
)
,
 
r
e
p
o
r
t
e
d
 
a
s
 
t
h
e
 
`
a
s
s
e
t
_
f
i
l
e
s
`
s
t
a
r
t
 
p
a
r
t
.
 
N
o
 
r
o
o
m
 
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
o
s
e
 
f
i
l
e
s
:
 
t
h
e
 
r
u
l
e
s
 
d
i
g
e
s
t
 
c
o
v
e
r
s
 
I
N
I
 
t
e
x
t
,
 
a
n
d
 
S
H
P
a
n
d
 
V
X
L
 
f
i
l
e
s
 
o
n
l
y
 
i
n
s
i
d
e
 
a
 
m
o
d
'
s
 
f
o
l
d
e
r
.
 
Y
e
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
 
r
e
a
d
s
 
t
h
e
m
.
 
A
 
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
'
s
 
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
 
t
i
m
e
s
 
a
 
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
 
u
n
f
o
l
d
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
a
l
e
,
 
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
u
n
t
 
o
f
 
a
n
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
h
a
t
 
a
f
f
e
c
t
s
 
p
l
a
y
 
i
t
s
 
e
n
d
,
 
t
h
a
t
 
o
f
 
a
 
d
e
p
l
o
y
m
e
n
t
'
s
,
 
t
h
e
 
P
s
y
c
h
i
c
 
D
o
m
i
n
a
t
o
r
'
s
o
r
 
t
h
e
 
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
'
s
 
w
h
a
t
 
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
 
r
e
s
o
u
r
c
e
 
s
p
a
w
n
e
r
'
s
 
i
t
s
 
g
r
o
w
t
h
,
 
a
 
m
a
i
n
 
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
'
s
 
l
o
a
d
 
a
n
d
f
i
r
s
t
 
l
i
m
b
'
s
 
s
i
z
e
 
a
 
s
h
o
t
'
s
 
o
r
i
g
i
n
,
 
a
 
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
 
i
m
a
g
e
'
s
 
l
e
n
g
t
h
 
i
t
s
 
r
u
b
b
l
e
,
 
a
s
c
o
r
c
h
i
n
g
 
o
r
 
c
r
a
t
e
r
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
'
s
 
l
a
r
g
e
 
o
r
 
s
m
a
l
l
 
f
r
a
m
e
 
i
t
s
 
s
m
u
d
g
e
,
 
t
h
e
 
f
i
r
s
t
 
w
e
a
t
h
e
r
 
b
o
l
t
'
s
h
e
i
g
h
t
 
t
h
e
 
s
t
o
r
m
'
s
 
c
l
o
u
d
s
,
 
a
n
d
 
i
n
 
a
n
 
A
r
e
s
 
g
a
m
e
 
a
 
p
a
r
t
i
c
l
e
'
s
 
l
o
a
d
e
d
 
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
.
 
T
w
o
 
g
a
m
e
s
 
w
h
o
s
e
 
f
i
l
e
s
 
d
i
f
f
e
r
e
d
 
i
n
 
o
n
e
 
o
f
 
t
h
e
s
e
 
u
s
e
d
 
t
o
 
s
t
a
r
t
 
a
n
d
 
l
e
a
v
e
s
t
e
p
 
i
n
 
m
i
d
-
m
a
t
c
h
;
 
n
o
w
 
t
h
e
y
 
a
r
e
 
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
s
t
a
r
t
,
 
b
y
 
L
A
N
'
s
 
s
t
a
r
t
u
p
 
h
a
n
d
s
h
a
k
e
 
a
n
d
b
y
 
t
h
e
 
r
e
l
a
y
 
a
l
i
k
e
,
 
w
i
t
h
 
t
h
e
 
s
t
a
r
t
-
m
i
s
m
a
t
c
h
 
b
o
x
.
 
T
h
e
 
n
u
m
b
e
r
 
f
o
l
d
s
 
n
o
t
h
i
n
g
 
t
h
a
t
 
o
n
l
y
d
r
a
w
s
:
 
o
t
h
e
r
 
p
i
x
e
l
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
l
e
t
t
e
,
 
a
 
m
o
d
e
l
'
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
,
 
w
h
i
c
h
 
f
i
l
e
 
s
u
p
p
l
i
e
d
 
a
n
i
m
a
g
e
,
 
t
h
e
 
f
r
a
m
e
s
 
o
f
 
a
n
 
e
f
f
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
h
a
t
 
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
 
b
u
t
 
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
,
 
o
r
 
a
s
m
u
d
g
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
'
s
 
f
r
a
m
e
 
s
i
z
e
 
o
n
 
t
h
e
 
s
a
m
e
 
s
i
d
e
 
o
f
 
t
h
e
 
s
i
z
e
 
t
e
s
t
 
t
h
e
 
s
m
u
d
g
e
 
p
i
c
k
m
a
k
e
s
.
 
A
 
g
r
a
p
h
i
c
s
 
p
a
c
k
 
t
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
o
l
d
e
d
 
v
a
l
u
e
s
 
p
l
a
y
s
 
w
i
t
h
 
g
a
m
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
.
 
O
f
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
-
o
n
l
y
 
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
 
s
o
m
e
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
a
i
t
s
 
o
n
,
 
o
n
l
y
 
a
 
u
n
i
t
'
s
`
D
e
p
l
o
y
i
n
g
A
n
i
m
=
`
,
 
t
h
e
 
P
s
y
c
h
i
c
 
D
o
m
i
n
a
t
o
r
'
s
 
t
w
o
 
a
n
d
 
t
h
e
 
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
'
s
 
c
l
o
u
d
s
 
a
r
e
f
o
l
d
e
d
 
y
e
t
.
 
A
 
r
e
f
u
s
e
d
 
g
a
m
e
 
i
s
 
n
o
t
 
t
o
l
d
 
w
h
i
c
h
 
p
a
r
t
 
d
i
f
f
e
r
e
d
,
 
s
o
 
i
t
s
 
b
o
x
 
n
a
m
e
s
 
w
h
a
t
 
i
t
s
o
w
n
 
f
o
l
d
e
r
 
c
h
a
n
g
e
s
:
 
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
a
n
g
e
d
 
g
a
m
e
 
f
i
l
e
s
,
 
e
v
e
r
y
 
g
a
m
e
-
f
o
l
d
e
r
 
f
i
l
e
 
w
h
o
s
e
p
i
c
t
u
r
e
 
o
r
 
m
o
d
e
l
 
g
i
v
e
s
 
t
h
e
 
n
u
m
b
e
r
 
a
n
o
t
h
e
r
 
v
a
l
u
e
 
t
h
a
n
 
t
h
e
 
c
o
p
y
 
a
 
r
e
t
a
i
l
 
i
n
s
t
a
l
l
 
r
e
a
d
s
,
o
r
 
o
n
e
 
a
 
r
e
t
a
i
l
 
i
n
s
t
a
l
l
 
l
a
c
k
s
 
(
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
i
l
e
_
i
n
p
u
t
_
f
o
l
d
e
r
_
f
i
l
e
s
`
;
 
e
a
c
h
 
b
i
n
d
e
r
 
h
o
l
d
s
t
h
e
 
f
i
l
e
 
i
t
 
r
e
a
d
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
a
t
 
c
o
p
y
,
 
`
r
e
t
a
i
l
_
s
o
u
r
c
e
s
:
:
F
o
l
d
e
r
F
i
l
e
s
`
)
.
 
A
 
f
i
l
e
 
t
h
a
t
 
o
n
l
y
r
e
d
r
a
w
s
 
i
s
 
n
o
t
 
n
a
m
e
d
,
 
n
o
r
 
o
n
e
 
f
r
o
m
 
t
h
e
 
s
h
i
p
p
e
d
 
a
r
c
h
i
v
e
s
,
 
a
n
d
 
a
 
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
'
s
 
o
w
n
 
f
i
l
e
s
a
r
e
 
l
e
f
t
 
o
u
t
,
 
a
s
 
t
h
e
 
r
u
l
e
s
 
d
i
g
e
s
t
 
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
m
 
w
i
t
h
 
t
h
e
 
m
o
d
(
`
a
g
r
e
e
m
e
n
t
:
:
m
a
t
c
h
_
p
i
c
t
u
r
e
_
f
i
l
e
s
`
)
.
 
T
h
e
 
b
o
x
 
n
a
m
e
s
 
t
h
r
e
e
 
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
 
l
o
g
 
a
l
l
 
o
f
 
t
h
e
m
.
A
 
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
 
m
a
t
c
h
 
t
h
a
t
 
n
a
m
e
s
 
s
u
c
h
 
a
 
f
i
l
e
 
d
o
e
s
 
n
o
t
 
p
o
i
n
t
 
a
t
 
t
h
e
 
l
a
u
n
c
h
e
r
,
 
w
h
o
s
e
 
r
u
l
e
s
p
a
r
t
s
 
l
e
a
v
e
 
t
h
o
s
e
 
f
i
l
e
s
 
o
u
t
.
 
O
n
 
L
A
N
 
t
h
e
 
r
e
f
u
s
a
l
 
k
e
e
p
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
 
t
e
x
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
i
s
l
i
s
t
.
 
N
o
t
h
i
n
g
 
n
e
w
 
i
s
 
e
x
c
h
a
n
g
e
d
 
a
n
d
 
t
h
e
 
i
d
e
n
t
i
t
y
 
s
t
a
y
s
 
3
2
 
b
y
t
e
s
.
A
 
g
a
m
e
 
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
 
t
h
i
s
 
i
s
 
a
n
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
,
 
w
h
i
c
h
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
 
r
e
f
u
s
e
s
 
f
i
r
s
t
;
 
a
r
o
l
l
b
a
c
k
 
s
t
a
r
t
s
 
s
u
c
h
 
g
a
m
e
s
 
t
o
g
e
t
h
e
r
 
a
g
a
i
n
.
A
t
 
e
a
c
h
 
d
e
a
d
l
i
n
e
,
 
m
i
s
s
i
n
g
 
i
n
p
u
t
 
i
s
 
e
m
p
t
y
;
 
a
 
c
o
m
m
a
n
d
 
j
o
i
n
s
 
t
h
e
 
n
e
x
t
 
u
n
s
e
a
l
e
d
f
r
a
m
e
.
 
T
h
e
 
s
e
n
d
e
r
 
a
l
s
o
 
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
a
t
 
c
o
m
m
i
t
.
E
a
c
h
 
r
e
l
a
y
 
s
e
a
l
s
 
a
t
 
m
o
s
t
 
3
2
 
b
a
t
c
h
e
s
 
o
f
 
i
t
s
 
o
w
n
 
p
l
a
y
e
r
s
 
i
n
t
o
 
a
 
f
r
a
m
e
(
`
M
A
X
_
F
R
A
M
E
_
B
A
T
C
H
E
S
`
)
,
 
a
n
d
 
a
 
f
e
d
e
r
a
t
e
d
 
m
a
t
c
h
'
s
 
f
r
a
m
e
 
m
e
r
g
e
s
 
t
h
o
s
e
 
o
f
 
u
p
 
t
o
 
s
i
x
r
e
l
a
y
s
 
(
`
M
A
X
_
F
E
D
E
R
A
T
E
D
_
R
E
L
A
Y
S
`
)
;
 
a
 
g
a
m
e
 
t
a
k
e
s
 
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
 
s
u
c
h
 
a
 
f
r
a
m
e
 
c
a
n
 
h
o
l
d
.
E
a
r
l
i
e
r
 
g
a
m
e
s
 
e
n
d
 
t
h
e
 
m
a
t
c
h
 
o
n
 
a
 
f
r
a
m
e
 
o
f
 
m
o
r
e
 
t
h
a
n
 
4
,
0
9
6
 
r
e
c
o
r
d
s
 
(
`
Q
u
e
u
e
F
u
l
l
`
)
,
w
h
a
t
 
3
2
 
f
u
l
l
 
b
a
t
c
h
e
s
 
h
o
l
d
.
 
R
a
i
s
i
n
g
 
e
i
t
h
e
r
 
l
i
m
i
t
 
i
n
 
t
h
e
 
r
e
l
a
y
s
 
e
n
d
s
 
b
u
s
y
 
m
a
t
c
h
e
s
t
h
a
t
 
w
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
s
 
b
u
i
l
t
 
b
e
f
o
r
e
 
i
t
,
 
s
o
 
i
t
 
r
a
i
s
e
s
 
`
O
L
D
E
S
T
_
A
D
M
I
T
T
E
D
`
 
t
o
o
.
F
r
a
m
e
s
 
u
s
e
 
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
 
E
v
e
n
t
 
c
o
d
e
c
 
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
 
q
u
e
u
e
s
,
 
w
i
t
h
 
a
 
f
r
e
s
h
 
c
o
m
p
r
e
s
s
i
o
n
c
a
c
h
e
 
p
e
r
 
s
e
l
f
-
c
o
n
t
a
i
n
e
d
 
b
a
t
c
h
.
 
B
a
t
c
h
e
s
 
t
r
a
v
e
l
 
i
n
 
p
l
a
i
n
 
t
e
x
t
:
 
t
h
e
 
r
e
l
a
y
 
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
m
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
 
p
e
r
-
h
o
p
 
M
A
C
 
a
u
t
h
e
n
t
i
c
a
t
e
s
 
t
h
e
m
.
 
A
 
b
a
t
c
h
'
s
 
E
v
e
n
t
 
p
a
c
k
e
t
 
h
e
a
d
e
r
i
s
 
n
o
t
 
s
e
n
t
;
 
e
a
c
h
 
c
l
i
e
n
t
 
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
 
f
r
o
m
 
t
h
e
 
b
a
t
c
h
'
s
 
s
o
u
r
c
e
 
a
n
d
 
f
r
a
m
e
.
 
A
 
b
a
t
c
h
t
h
a
t
 
d
o
e
s
 
n
o
t
 
d
e
c
o
d
e
,
 
o
r
 
w
h
o
s
e
 
H
o
u
s
e
 
i
s
 
n
o
t
 
i
t
s
 
s
o
u
r
c
e
'
s
,
 
m
a
k
e
s
 
i
t
s
 
s
e
n
d
e
r
 
l
e
a
v
e
a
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
 
o
n
 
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
,
 
a
s
 
i
f
 
b
y
 
L
e
a
v
e
;
 
t
h
e
 
r
e
s
t
 
o
f
 
i
t
s
 
s
t
r
e
a
m
 
i
s
 
i
g
n
o
r
e
d
.
O
n
l
i
n
e
 
a
n
d
 
o
n
 
L
A
N
,
 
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
 
a
l
s
o
 
d
r
o
p
s
 
a
 
r
e
c
e
i
v
e
d
 
o
r
d
e
r
 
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
,
 
w
a
l
l
 
o
r
b
o
m
b
 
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
 
H
o
u
s
e
 
o
w
n
s
,
 
a
n
d
 
a
 
p
l
a
n
'
s
 
d
i
s
p
a
t
c
h
 
(
M
E
G
A
M
I
S
S
I
O
N
 
p
l
a
n
n
i
n
g
 
f
l
a
g
 
2
)
,
w
h
i
c
h
 
e
a
c
h
 
c
l
i
e
n
t
'
s
 
p
l
a
n
n
e
r
 
a
d
d
s
 
i
t
s
e
l
f
 
a
n
d
 
n
e
v
e
r
 
s
e
n
d
s
;
 
g
a
m
e
m
d
 
t
r
u
s
t
s
 
b
o
t
h
.
N
o
 
p
a
c
k
e
t
 
c
h
a
n
g
e
s
:
 
o
l
d
e
r
 
b
u
i
l
d
s
 
a
r
e
 
r
e
f
u
s
e
d
 
b
y
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
a
d
m
i
t
s
 
t
h
e
s
e
 
o
r
d
e
r
s
 
a
g
a
i
n
.
R
e
d
u
n
d
a
n
c
y
 
f
o
l
l
o
w
s
 
e
a
c
h
 
p
l
a
y
e
r
'
s
 
m
e
a
s
u
r
e
d
 
l
i
n
k
(
`
s
e
r
v
i
c
e
s
/
r
e
l
a
y
/
a
d
a
p
t
i
v
e
-
t
r
a
n
s
p
o
r
t
/
s
p
e
c
.
m
d
`
)
.
 
O
n
e
 
m
e
r
g
e
d
 
U
P
L
I
N
K
 
r
e
q
u
e
s
t
 
c
a
r
r
i
e
s
u
n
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
d
 
b
a
t
c
h
e
s
,
 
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
 
w
a
t
e
r
m
a
r
k
,
 
t
h
e
 
p
e
r
-
h
o
p
 
r
e
c
e
i
p
t
 
f
e
e
d
b
a
c
k
,
c
h
e
c
k
s
u
m
s
 
a
n
d
 
p
a
c
e
.
 
T
h
e
 
r
e
l
a
y
 
p
u
s
h
e
s
 
e
a
c
h
 
t
u
r
n
 
p
a
c
k
e
d
,
 
w
i
t
h
 
t
h
e
 
r
e
a
d
e
r
'
s
u
n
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
d
 
r
e
c
o
r
d
s
 
p
i
g
g
y
b
a
c
k
e
d
 
i
n
t
o
 
t
h
e
 
s
p
a
c
e
 
t
h
e
 
t
u
r
n
 
l
e
a
v
e
s
.
 
A
 
g
o
o
d
 
l
i
n
k
s
e
n
d
s
 
e
a
c
h
 
b
a
t
c
h
 
a
n
d
 
t
u
r
n
 
o
n
c
e
.
 
A
 
l
o
s
s
y
 
l
i
n
k
 
a
l
s
o
 
g
e
t
s
 
1
6
 
m
s
 
u
p
l
i
n
k
 
c
o
p
i
e
s
 
a
n
d
8
 
m
s
 
d
o
w
n
l
i
n
k
 
r
e
p
e
a
t
s
;
 
a
 
j
i
t
t
e
r
y
 
l
i
n
k
 
g
e
t
s
 
o
n
l
y
 
t
h
e
 
d
o
w
n
l
i
n
k
 
r
e
p
e
a
t
s
.
 
A
 
c
o
n
g
e
s
t
e
d
l
i
n
k
 
g
e
t
s
 
n
e
i
t
h
e
r
,
 
a
n
d
 
a
 
s
i
l
e
n
t
 
o
n
e
 
o
n
l
y
 
p
r
o
b
e
s
.
 
L
o
s
s
e
s
 
t
h
a
t
 
t
h
e
 
r
e
c
e
i
p
t
 
f
e
e
d
b
a
c
k
s
h
o
w
s
 
a
r
e
 
r
e
t
r
a
n
s
m
i
t
t
e
d
 
b
y
 
t
h
e
 
r
e
l
a
y
;
 
a
 
l
a
s
t
i
n
g
 
g
a
p
 
f
a
l
l
s
 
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
x
i
s
t
i
n
g
r
e
p
l
a
y
 
r
e
a
d
e
r
.
 
C
l
i
e
n
t
s
 
a
n
d
 
r
e
l
a
y
 
s
h
i
p
 
t
o
g
e
t
h
e
r
:
 
o
l
d
e
r
 
c
l
i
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
 
s
u
p
p
o
r
t
e
d
.
E
v
e
r
y
 
d
a
t
a
g
r
a
m
 
u
s
e
s
 
t
h
e
 
c
o
m
p
a
c
t
 
e
n
v
e
l
o
p
e
(
`
s
e
r
v
i
c
e
s
/
r
e
l
a
y
/
b
a
n
d
w
i
d
t
h
-
c
o
m
p
a
c
t
i
o
n
/
s
p
e
c
.
m
d
`
)
:
 
a
 
3
2
-
b
i
t
 
s
e
s
s
i
o
n
 
t
h
e
 
r
e
l
a
y
a
s
s
i
g
n
s
 
a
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
,
 
a
 
3
2
-
b
i
t
 
h
o
p
 
s
e
q
u
e
n
c
e
 
a
n
d
 
a
 
4
-
b
y
t
e
 
t
r
u
n
c
a
t
e
d
 
H
M
A
C
,
 
1
3
 
b
y
t
e
s
i
n
 
a
l
l
.
 
H
i
s
t
o
r
y
 
p
a
c
k
s
 
e
n
c
o
d
e
 
e
a
c
h
 
r
e
c
o
r
d
 
r
e
l
a
t
i
v
e
 
t
o
 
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
 
o
n
e
 
a
n
d
 
d
e
c
o
d
e
a
l
o
n
e
.
 
T
h
e
 
r
e
c
e
i
v
i
n
g
 
c
l
i
e
n
t
 
r
e
b
u
i
l
d
s
 
t
h
e
 
s
a
m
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
 
r
e
c
o
r
d
s
,
 
s
o
 
j
o
u
r
n
a
l
,
r
e
p
l
a
y
 
a
n
d
 
f
e
d
e
r
a
t
i
o
n
 
a
r
e
 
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
I
n
 
a
 
m
a
t
c
h
 
p
l
a
y
e
d
 
t
h
r
o
u
g
h
 
o
n
e
 
r
e
l
a
y
,
 
a
n
y
 
p
l
a
y
e
r
c
a
n
 
u
s
e
 
t
h
e
 
P
a
u
s
e
 
k
e
y
 
o
r
 
O
p
t
i
o
n
s
'
 
*
*
P
a
u
s
e
 
A
l
l
 
P
l
a
y
e
r
s
*
*
 
/
 
*
*
R
e
s
u
m
e
 
A
l
l
 
P
l
a
y
e
r
s
*
*
b
u
t
t
o
n
,
 
o
r
 
t
y
p
e
 
`
/
p
a
u
s
e
`
 
o
r
 
`
/
r
e
s
u
m
e
`
 
a
s
 
a
 
w
h
o
l
e
 
l
i
n
e
 
i
n
 
m
a
t
c
h
 
c
h
a
t
.
 
S
u
c
h
 
a
 
l
i
n
e
g
o
e
s
 
o
u
t
 
a
s
 
c
h
a
t
 
t
o
 
i
t
s
 
r
e
c
i
p
i
e
n
t
s
 
l
i
k
e
 
a
n
y
 
o
t
h
e
r
,
 
s
o
 
t
h
e
y
 
r
e
a
d
 
w
h
o
 
a
s
k
e
d
;
 
i
n
 
a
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
 
p
a
u
s
e
 
i
t
 
a
n
s
w
e
r
s
 
t
h
a
t
 
p
a
u
s
i
n
g
 
i
s
 
n
o
t
 
a
v
a
i
l
a
b
l
e
.
A
 
p
a
u
s
e
 
m
a
r
k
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
 
r
e
l
a
y
'
s
 
l
a
s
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
 
f
r
a
m
e
;
 
c
l
i
e
n
t
s
 
f
i
n
i
s
h
 
t
h
a
t
s
a
m
e
 
f
r
a
m
e
 
a
n
d
 
s
t
o
p
.
 
R
e
s
u
m
e
 
u
s
e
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
 
a
u
t
h
e
n
t
i
c
a
t
e
d
 
c
o
n
t
r
o
l
,
 
s
o
 
i
t
 
w
o
r
k
s
w
h
i
l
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
i
c
k
s
 
a
r
e
 
s
t
o
p
p
e
d
.
 
B
o
t
h
 
m
a
r
k
e
r
s
 
u
s
e
 
t
h
e
 
n
o
r
m
a
l
 
o
r
d
e
r
e
d
h
i
s
t
o
r
y
 
a
n
d
 
r
e
p
l
a
y
 
r
e
c
o
v
e
r
y
,
 
a
n
d
 
e
a
c
h
 
n
a
m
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
 
w
h
o
 
a
s
k
e
d
:
 
o
n
c
e
 
a
c
l
i
e
n
t
'
s
 
w
o
r
l
d
 
r
e
a
c
h
e
s
 
o
n
e
,
 
t
h
e
 
o
t
h
e
r
 
p
l
a
y
e
r
s
 
a
n
d
 
w
a
t
c
h
e
r
s
 
r
e
a
d
 
"
<
n
a
m
e
>
 
p
a
u
s
e
d
t
h
e
 
g
a
m
e
.
"
 
o
r
 
"
<
n
a
m
e
>
 
r
e
s
u
m
e
d
 
t
h
e
 
g
a
m
e
.
"
 
A
 
r
e
j
o
i
n
i
n
g
 
g
a
m
e
 
s
h
o
w
s
 
o
n
l
y
 
t
h
o
s
e
 
i
t
s
w
o
r
l
d
 
r
e
a
c
h
e
s
 
a
f
t
e
r
 
c
a
t
c
h
i
n
g
 
u
p
.
 
E
a
c
h
 
g
a
m
e
 
a
l
s
o
 
k
e
e
p
s
 
a
 
m
e
s
s
a
g
e
 
r
o
w
 
w
h
i
l
e
 
i
t
s
o
w
n
 
r
e
q
u
e
s
t
 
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
 
r
e
l
a
y
 
a
n
d
 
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
 
p
a
u
s
e
d
 
f
o
r
 
a
l
l
 
p
l
a
y
e
r
s
.
C
o
n
n
e
c
t
i
o
n
s
,
 
c
h
a
t
 
a
n
d
 
t
i
c
k
e
t
 
r
e
n
e
w
a
l
 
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
;
 
a
c
c
e
p
t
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
 
i
n
p
u
t
s
 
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
i
r
 
a
s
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
s
 
a
f
t
e
r
 
r
e
s
u
m
e
.
O
p
e
n
i
n
g
 
O
p
t
i
o
n
s
 
a
l
o
n
e
 
r
e
m
a
i
n
s
 
l
o
c
a
l
.
 
A
f
t
e
r
 
a
 
r
e
s
u
m
e
 
n
o
b
o
d
y
 
c
a
n
 
p
a
u
s
e
 
a
g
a
i
n
 
f
o
r
3
0
 
s
e
c
o
n
d
s
.
 
C
o
n
f
i
r
m
i
n
g
 
L
e
a
v
e
 
r
e
s
u
m
e
s
 
a
s
 
n
e
e
d
e
d
 
u
n
t
i
l
 
t
h
e
 
q
u
e
u
e
d
 
E
X
I
T
 
e
x
e
c
u
t
e
s
.
S
h
a
r
e
d
 
p
a
u
s
e
d
 
t
i
m
e
 
i
s
 
e
x
c
l
u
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
 
d
u
r
a
t
i
o
n
.
A
 
d
i
r
e
c
t
 
L
A
N
 
m
a
t
c
h
 
a
n
d
 
a
 
m
a
t
c
h
 
s
p
r
e
a
d
 
o
v
e
r
 
s
e
v
e
r
a
l
 
r
e
l
a
y
s
 
c
a
n
n
o
t
 
p
a
u
s
e
.
P
u
s
h
e
d
 
c
l
i
e
n
t
s
 
u
s
e
 
a
 
l
o
c
a
l
 
a
d
a
p
t
i
v
e
 
p
l
a
y
o
u
t
 
s
c
h
e
d
u
l
e
 
b
a
s
e
d
 
o
n
 
s
o
c
k
e
t
 
r
e
c
e
i
p
t
t
i
m
e
s
t
a
m
p
s
.
 
I
t
 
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
 
n
o
 
a
d
d
e
d
 
b
u
f
f
e
r
 
a
n
d
 
c
a
n
 
r
e
s
e
r
v
e
 
a
t
 
m
o
s
t
 
2
0
 
m
s
 
o
r
 
o
n
e
f
r
a
m
e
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
 
i
s
 
s
m
a
l
l
e
r
,
 
t
o
 
a
b
s
o
r
b
 
j
i
t
t
e
r
.
 
A
n
 
e
a
r
l
y
 
r
e
c
e
i
p
t
 
m
o
v
e
s
 
t
h
e
s
c
h
e
d
u
l
e
 
e
a
r
l
i
e
r
,
 
s
o
 
n
o
 
h
o
l
d
 
e
x
c
e
e
d
s
 
t
h
a
t
 
r
e
s
e
r
v
e
.
 
S
t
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
 
g
r
a
d
u
a
l
l
y
r
e
d
u
c
e
s
 
t
h
e
 
r
e
s
e
r
v
e
.
 
T
h
e
 
r
e
l
a
y
 
s
t
i
l
l
 
o
w
n
s
 
t
h
e
 
c
l
o
c
k
;
 
l
o
c
a
l
 
p
a
c
i
n
g
 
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
s
c
o
m
m
a
n
d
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
 
o
r
d
e
r
 
o
r
 
a
n
o
t
h
e
r
 
p
l
a
y
e
r
'
s
 
p
r
o
g
r
e
s
s
.
 
A
 
s
t
a
l
l
e
d
 
o
r
 
s
l
o
w
 
c
l
i
e
n
t
c
a
t
c
h
e
s
 
u
p
 
t
h
r
o
u
g
h
 
a
t
 
m
o
s
t
 
e
i
g
h
t
 
o
r
d
i
n
a
r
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
 
p
e
r
 
s
e
r
v
i
c
e
 
w
a
k
e
,
 
t
h
e
n
 
y
i
e
l
d
s
 
t
o
 
i
n
p
u
t
.
 
I
t
 
d
r
a
w
s
 
o
n
c
e
 
n
o
 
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
 
s
o
 
a
 
c
l
i
e
n
t
 
t
h
a
t
 
d
r
a
w
s
 
s
l
o
w
e
r
 
t
h
a
n
 
t
h
e
 
m
a
t
c
h
 
r
a
t
e
 
s
h
o
w
s
 
a
 
s
t
e
a
d
y
 
n
u
m
b
e
r
 
o
f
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
i
c
t
u
r
e
 
i
n
s
t
e
a
d
 
o
f
 
f
a
l
l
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
n
d
 
c
a
t
c
h
i
n
g
 
u
p
 
i
n
 
b
u
r
s
t
s
.
 
A
p
i
c
t
u
r
e
 
s
t
a
n
d
s
 
a
t
 
m
o
s
t
 
f
o
u
r
 
r
e
c
e
n
t
 
d
r
a
w
 
t
i
m
e
s
 
(
a
t
 
l
e
a
s
t
 
5
0
 
m
s
)
:
 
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
 
f
o
u
r
 
f
i
f
t
h
s
 
o
f
 
t
h
e
 
t
i
m
e
 
t
h
e
 
r
e
l
a
y
 
e
x
p
e
c
t
s
 
a
 
p
l
a
y
e
r
'
s
 
t
i
c
k
 
c
o
s
t
 
t
o
h
o
l
d
.
 
I
t
 
n
e
v
e
r
 
s
k
i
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
 
t
i
c
k
s
,
 
a
n
d
 
p
a
c
i
n
g
 
n
e
v
e
r
 
i
n
t
e
r
r
u
p
t
s
 
a
n
a
l
r
e
a
d
y
-
s
t
a
r
t
e
d
 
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
.
A
n
 
a
g
r
e
e
d
 
r
e
s
u
m
e
 
r
e
s
e
t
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
o
u
t
 
c
l
o
c
k
 
s
o
 
p
a
u
s
e
d
 
t
i
m
e
 
c
r
e
a
t
e
s
 
n
o
 
c
a
t
c
h
-
u
p
 
d
e
b
t
.
A
 
p
l
a
y
e
r
 
w
h
o
s
e
 
P
C
 
c
a
n
n
o
t
 
k
e
e
p
 
u
p
 
s
l
o
w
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
 
w
i
t
h
i
n
 
l
i
m
i
t
s
.
 
E
a
c
h
 
c
l
i
e
n
t
r
e
p
o
r
t
s
 
a
b
o
u
t
 
o
n
c
e
 
a
 
s
e
c
o
n
d
 
w
h
e
t
h
e
r
 
i
t
 
i
s
 
c
a
t
c
h
i
n
g
 
u
p
 
(
f
r
a
m
e
s
 
h
a
v
e
 
w
a
i
t
e
d
 
o
n
 
i
t
f
o
r
 
t
w
o
 
s
e
c
o
n
d
s
)
 
o
r
 
b
e
h
i
n
d
 
(
a
l
s
o
,
 
t
w
o
 
s
e
c
o
n
d
s
 
i
n
 
a
 
r
o
w
,
 
i
t
 
r
a
n
 
s
o
m
e
 
b
u
t
 
f
e
w
e
r
t
h
a
n
 
t
h
e
 
r
e
l
a
y
 
s
e
a
l
e
d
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
,
 
a
 
p
a
u
s
e
d
 
o
r
 
r
e
j
o
i
n
i
n
g
 
m
a
t
c
h
 
a
n
d
 
a
 
w
o
r
l
d
t
h
a
t
 
r
a
n
 
n
o
 
f
r
a
m
e
s
 
n
e
v
e
r
 
c
o
u
n
t
 
a
s
 
b
e
h
i
n
d
.
 
T
h
e
 
r
e
l
a
y
 
t
h
e
n
 
s
e
a
l
s
 
a
t
 
t
h
e
 
f
a
s
t
e
s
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
 
r
a
t
e
 
a
t
 
m
o
s
t
 
n
i
n
e
 
t
e
n
t
h
s
 
o
f
 
w
h
a
t
 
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
 
r
a
n
,
 
s
o
 
i
t
 
a
l
s
o
 
d
r
a
i
n
s
t
h
e
 
f
r
a
m
e
s
 
w
a
i
t
i
n
g
 
o
n
 
i
t
:
 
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
o
w
 
s
l
o
w
e
r
 
b
u
t
 
n
e
v
e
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
w
o
 
r
o
w
s
b
e
l
o
w
 
t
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
 
s
p
e
e
d
 
(
6
0
 
f
r
a
m
e
s
 
a
 
s
e
c
o
n
d
 
g
o
e
s
 
n
o
 
l
o
w
e
r
 
t
h
a
n
 
3
0
)
,
 
w
i
t
h
 
a
t
l
e
a
s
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
 
b
e
t
w
e
e
n
 
c
h
a
n
g
e
s
.
 
A
 
c
l
i
e
n
t
 
a
l
s
o
 
r
e
p
o
r
t
s
 
i
t
s
 
9
0
t
h
-
p
e
r
c
e
n
t
i
l
e
 
t
i
c
k
c
o
s
t
:
 
a
 
p
l
a
y
e
r
 
w
h
o
s
e
 
t
i
c
k
s
 
w
o
u
l
d
 
h
o
l
d
 
t
h
e
 
r
a
t
e
 
o
n
l
y
 
d
r
a
w
s
 
s
l
o
w
l
y
 
a
n
d
 
s
l
o
w
s
 
n
o
b
o
d
y
,
u
n
l
e
s
s
 
i
t
 
s
t
a
y
s
 
b
e
h
i
n
d
 
f
o
r
 
t
w
o
 
s
e
c
o
n
d
s
 
r
u
n
n
i
n
g
 
f
e
w
e
r
 
f
r
a
m
e
s
 
t
h
a
n
 
t
h
e
 
r
e
l
a
y
 
s
e
a
l
s
,
w
h
e
n
 
w
h
a
t
 
i
t
 
r
a
n
 
d
e
c
i
d
e
s
.
 
N
o
r
 
d
o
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
 
s
p
e
e
d
 
u
p
 
p
a
s
t
 
n
i
n
e
 
t
e
n
t
h
s
 
o
f
 
w
h
a
t
 
s
u
c
h
 
a
p
l
a
y
e
r
 
r
a
n
 
w
h
i
l
e
 
b
e
h
i
n
d
,
 
f
o
r
 
f
i
v
e
 
m
i
n
u
t
e
s
,
 
u
n
l
e
s
s
 
i
t
s
 
t
i
c
k
s
 
g
o
t
 
a
 
t
e
n
t
h
 
q
u
i
c
k
e
r
 
s
i
n
c
e
.
A
f
t
e
r
 
3
0
 
s
e
c
o
n
d
s
 
w
i
t
h
 
n
o
b
o
d
y
 
b
e
h
i
n
d
 
o
r
c
a
t
c
h
i
n
g
 
u
p
,
 
n
o
t
 
c
o
u
n
t
i
n
g
 
p
a
u
s
e
d
 
t
i
m
e
,
 
i
t
 
t
r
i
e
s
 
o
n
e
 
r
o
w
 
f
a
s
t
e
r
;
 
a
 
s
l
o
w
d
o
w
n
w
i
t
h
i
n
 
3
0
 
s
e
c
o
n
d
s
 
o
f
 
t
h
a
t
 
d
o
u
b
l
e
s
 
t
h
e
 
w
a
i
t
,
 
u
p
 
t
o
 
f
i
v
e
 
m
i
n
u
t
e
s
.
 
E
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
s
h
o
w
s
 
"
<
p
l
a
y
e
r
>
 
i
s
 
s
l
o
w
i
n
g
 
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
.
"
 
a
n
d
,
 
o
n
c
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
 
b
a
c
k
 
a
t
 
i
t
s
o
w
n
 
s
p
e
e
d
,
 
"
G
a
m
e
 
s
p
e
e
d
 
i
s
 
b
a
c
k
 
t
o
 
n
o
r
m
a
l
.
"
 
A
 
r
a
t
e
 
c
h
a
n
g
e
 
i
s
 
a
 
m
a
r
k
e
r
 
i
n
 
t
h
e
s
t
r
e
a
m
,
 
s
o
 
o
n
l
y
 
p
l
a
y
o
u
t
 
p
a
c
i
n
g
 
c
h
a
n
g
e
s
:
 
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
 
i
t
s
 
s
a
v
e
s
 
a
n
d
 
r
e
p
l
a
y
s
k
e
e
p
 
t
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
 
f
r
a
m
e
 
r
a
t
e
,
 
a
n
d
 
a
 
r
e
p
l
a
y
 
p
l
a
y
s
 
a
t
 
t
h
a
t
 
s
p
e
e
d
.
 
A
 
m
a
t
c
h
s
p
r
e
a
d
 
o
v
e
r
 
s
e
v
e
r
a
l
 
r
e
l
a
y
s
 
s
l
o
w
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
;
 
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
l
a
y
 
d
e
c
i
d
e
s
 
f
o
r
 
a
l
l
.
N
a
t
i
v
e
 
l
o
c
k
s
t
e
p
 
i
n
s
t
e
a
d
 
s
l
o
w
s
 
e
v
e
r
y
 
m
a
t
c
h
 
t
o
 
i
t
s
 
s
l
o
w
e
s
t
 
p
l
a
y
e
r
 
(
P
r
o
c
e
s
s
N
e
t
w
o
r
k
`
0
x
0
0
6
4
7
B
F
4
.
.
0
x
0
0
6
4
7
E
6
D
`
)
.
A
 
l
o
b
b
y
 
t
h
a
t
 
t
u
r
n
s
 
o
n
 
c
o
n
t
i
n
u
o
u
s
 
p
a
c
i
n
g
 
(
c
e
r
t
i
f
i
c
a
t
e
 
f
l
a
g
s
 
b
i
t
 
2
,
 
b
e
l
o
w
)
 
l
e
t
s
 
t
h
e
r
e
l
a
y
 
s
e
a
l
 
a
t
 
a
n
y
 
w
h
o
l
e
 
r
a
t
e
 
i
n
s
t
e
a
d
 
o
f
 
G
a
m
e
 
S
p
e
e
d
 
r
o
w
s
,
 
a
s
 
l
o
c
k
s
t
e
p
 
L
A
N
 
p
l
a
y
f
o
l
l
o
w
s
 
i
t
s
 
s
l
o
w
e
s
t
 
p
l
a
y
e
r
:
 
a
 
s
l
o
w
 
p
l
a
y
e
r
 
s
l
o
w
s
 
t
h
e
 
m
a
t
c
h
 
t
o
 
i
t
s
 
h
o
l
d
a
b
l
e
 
r
a
t
e
,
n
i
n
e
 
t
e
n
t
h
s
 
o
f
 
w
h
a
t
 
i
t
 
r
a
n
 
w
h
i
l
e
 
b
e
h
i
n
d
,
 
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
 
f
r
a
m
e
 
a
n
d
 
a
t
 
m
o
s
t
 
a
q
u
a
r
t
e
r
 
s
l
o
w
e
r
 
a
t
 
a
 
t
i
m
e
,
 
n
e
v
e
r
 
b
e
l
o
w
 
1
0
 
f
r
a
m
e
s
 
a
 
s
e
c
o
n
d
.
 
A
 
p
l
a
y
e
r
 
w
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
k
e
e
p
 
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
e
n
 
s
e
c
o
n
d
s
 
t
h
o
u
g
h
 
i
t
 
r
u
n
s
 
a
s
 
m
a
n
y
 
a
s
 
t
h
e
 
r
e
l
a
y
 
s
e
a
l
s
 
s
l
o
w
s
 
i
t
a
 
t
w
e
n
t
i
e
t
h
,
 
s
o
 
t
h
a
t
 
b
a
c
k
l
o
g
 
d
r
a
i
n
s
.
 
A
f
t
e
r
 
a
 
t
h
i
r
d
 
o
f
 
t
h
e
 
r
a
i
s
e
 
w
a
i
t
 
t
h
e
 
m
a
t
c
h
s
p
e
e
d
s
 
u
p
 
h
a
l
f
 
t
h
e
 
w
a
y
 
t
o
 
t
h
e
 
s
l
o
w
e
s
t
 
p
l
a
y
e
r
'
s
 
c
e
i
l
i
n
g
,
 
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
 
f
r
a
m
e
 
a
n
d
a
t
 
m
o
s
t
 
a
 
t
e
n
t
h
 
o
f
 
i
t
s
 
r
a
t
e
 
a
t
 
a
 
t
i
m
e
,
 
u
p
 
t
o
 
i
t
s
 
o
w
n
 
s
p
e
e
d
.
 
T
h
e
 
c
e
i
l
i
n
g
 
i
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
'
s
 
t
i
c
k
 
c
o
s
t
 
a
n
d
 
n
i
n
e
t
e
e
n
 
t
w
e
n
t
i
e
t
h
s
 
o
f
 
w
h
a
t
 
i
t
 
r
a
n
 
i
n
 
a
 
t
e
n
-
s
e
c
o
n
d
b
a
c
k
l
o
g
 
o
r
 
w
h
e
n
 
i
t
 
f
e
l
l
 
b
e
h
i
n
d
 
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
 
w
i
t
h
i
n
 
f
i
v
e
 
m
i
n
u
t
e
s
,
 
s
o
 
a
 
h
i
t
c
h
 
o
f
 
a
f
e
w
 
s
e
c
o
n
d
s
 
h
o
l
d
s
 
n
o
t
h
i
n
g
 
b
a
c
k
.
 
M
e
s
s
a
g
e
s
,
 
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
 
s
a
v
e
s
 
a
r
e
 
a
s
 
a
b
o
v
e
.
T
h
e
 
l
o
b
b
y
 
e
n
a
b
l
e
s
 
c
o
n
t
i
n
u
o
u
s
 
p
a
c
i
n
g
 
o
n
l
y
 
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
a
r
t
i
c
i
p
a
t
i
n
g
 
r
e
l
a
y
 
a
n
d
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
 
g
a
m
e
 
b
u
i
l
d
 
s
u
p
p
o
r
t
 
b
i
t
 
2
.
 
A
n
 
o
l
d
e
r
 
g
a
m
e
 
r
e
j
e
c
t
s
 
t
h
e
 
g
r
a
n
t
 
w
i
t
h
“
i
n
v
a
l
i
d
 
g
a
m
e
p
l
a
y
 
c
l
o
c
k
”
.
 
A
n
 
o
l
d
e
r
 
r
e
l
a
y
 
s
i
l
e
n
t
l
y
 
d
r
o
p
s
 
t
h
e
 
R
e
a
d
y
 
r
e
q
u
e
s
t
,
 
s
o
a
n
 
u
p
g
r
a
d
e
d
 
g
a
m
e
 
c
a
n
 
k
e
e
p
 
r
e
t
r
y
i
n
g
.
 
F
o
r
 
a
 
r
o
l
l
b
a
c
k
,
 
s
t
o
p
 
i
s
s
u
i
n
g
 
c
o
n
t
i
n
u
o
u
s
c
e
r
t
i
f
i
c
a
t
e
s
 
t
o
 
n
e
w
 
m
a
t
c
h
e
s
 
a
n
d
 
l
e
t
 
a
c
t
i
v
e
 
c
o
n
t
i
n
u
o
u
s
 
m
a
t
c
h
e
s
 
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
d
o
w
n
g
r
a
d
i
n
g
 
t
h
e
i
r
 
r
e
l
a
y
s
.
W
h
e
n
 
t
h
e
 
l
o
b
b
y
 
a
d
m
i
t
s
 
a
 
m
a
t
c
h
 
o
n
 
t
h
r
e
e
 
o
r
 
m
o
r
e
 
r
e
l
a
y
s
 
w
i
t
h
 
f
e
d
e
r
a
t
i
o
n
a
d
j
u
d
i
c
a
t
i
o
n
,
 
a
 
r
e
l
a
y
 
m
i
s
s
i
n
g
 
f
o
r
 
t
e
n
 
m
i
n
u
t
e
s
 
e
n
d
s
 
t
h
a
t
 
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
 
w
i
n
n
e
r
.
A
 
s
h
o
r
t
 
o
u
t
a
g
e
 
k
e
e
p
s
 
i
t
s
 
p
l
a
c
e
.
 
L
o
s
i
n
g
 
a
 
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
 
c
o
n
n
e
c
t
i
o
n
 
s
t
i
l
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
 
o
r
d
i
n
a
r
y
 
r
e
c
o
n
n
e
c
t
 
r
u
l
e
 
b
e
l
o
w
.
 
E
a
c
h
 
s
u
r
v
i
v
i
n
g
 
r
e
l
a
y
 
p
r
o
p
a
g
a
t
e
s
 
a
 
c
o
n
f
i
r
m
e
d
f
a
i
l
u
r
e
 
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
 
m
i
s
s
i
n
g
 
r
e
l
a
y
 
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
d
 
t
h
e
 
s
t
a
r
t
;
 
i
t
 
c
r
e
a
t
e
s
 
n
o
 
p
l
a
y
e
r
d
e
p
a
r
t
u
r
e
 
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
 
f
r
a
m
e
s
 
t
o
 
b
r
i
d
g
e
 
t
h
e
 
g
a
p
.
 
C
u
r
r
e
n
t
 
g
a
m
e
s
 
a
n
d
 
w
a
t
c
h
e
r
s
s
h
o
w
 
w
h
a
t
 
h
a
p
p
e
n
e
d
,
 
a
n
d
 
r
e
l
e
a
s
e
d
 
g
a
m
e
s
 
s
h
o
w
 
a
 
c
o
n
n
e
c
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
.
T
h
e
 
r
e
l
a
y
 
a
n
d
 
l
o
b
b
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
 
g
a
t
e
s
 
a
r
e
 
i
n
 
[
t
h
e
 
r
e
l
a
y
 
g
u
i
d
e
]
(
.
.
/
s
e
r
v
i
c
e
s
/
r
e
l
a
y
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
)
.
T
h
e
 
r
e
l
a
y
 
k
e
e
p
s
 
a
 
b
o
u
n
d
e
d
 
R
A
M
 
c
a
c
h
e
 
a
n
d
 
t
h
e
 
f
u
l
l
 
m
a
t
c
h
 
j
o
u
r
n
a
l
 
o
n
 
d
i
s
k
.
 
T
h
e
j
o
u
r
n
a
l
 
i
s
 
n
o
t
 
e
n
c
r
y
p
t
e
d
:
 
i
t
 
h
o
l
d
s
 
p
l
a
i
n
 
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
 
r
e
l
i
e
s
 
o
n
 
f
i
l
e
 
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
s
.
 
T
e
m
p
o
r
a
r
y
 
c
o
n
n
e
c
t
i
o
n
 
l
o
s
s
 
k
e
e
p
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
'
s
 
i
d
e
n
t
i
t
y
,
 
u
n
i
t
s
,
 
i
n
p
u
t
 
c
u
r
s
o
r
a
n
d
 
w
o
r
l
d
 
i
n
 
t
h
e
 
m
a
t
c
h
;
 
t
h
e
 
c
l
i
e
n
t
 
r
e
n
e
w
s
 
i
t
s
 
t
i
c
k
e
t
 
a
n
d
 
r
e
a
d
s
 
m
i
s
s
e
d
 
f
r
a
m
e
s
 
w
h
e
n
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
 
r
e
t
u
r
n
s
.
 
T
h
e
 
g
a
m
e
 
s
h
o
w
s
 
R
e
c
o
n
n
e
c
t
i
n
g
 
o
r
 
C
a
t
c
h
i
n
g
 
u
p
 
a
s
 
a
 
m
e
s
s
a
g
e
r
o
w
 
w
h
i
l
e
 
h
e
a
l
t
h
y
 
c
l
i
e
n
t
s
 
c
o
n
t
i
n
u
e
.
 
S
u
c
h
 
a
 
r
o
w
,
 
a
n
d
 
t
h
e
 
s
h
a
r
e
d
 
p
a
u
s
e
'
s
,
 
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
 
m
e
s
s
a
g
e
 
l
i
s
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
t
a
t
e
 
l
a
s
t
s
;
 
i
t
 
c
o
m
e
s
 
a
n
d
 
g
o
e
s
 
o
n
l
y
 
o
n
c
e
 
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
l
d
 
f
o
r
 
a
 
s
e
c
o
n
d
,
 
s
o
 
a
 
s
h
o
r
t
 
d
i
p
 
a
d
d
s
 
n
o
 
r
o
w
.
 
O
n
c
e
 
t
h
e
 
r
e
l
a
y
 
h
a
s
h
e
a
r
d
 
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
 
a
 
p
l
a
y
e
r
 
o
f
 
a
 
s
t
a
r
t
e
d
 
m
a
t
c
h
 
f
o
r
 
1
0
 
s
e
c
o
n
d
s
,
 
t
h
e
 
o
t
h
e
r
p
l
a
y
e
r
s
 
r
e
a
d
 
"
<
n
a
m
e
>
 
i
s
 
n
o
t
 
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
.
"
,
 
a
n
d
 
"
<
n
a
m
e
>
 
i
s
 
b
a
c
k
.
"
 
w
h
e
n
 
i
t
 
h
e
a
r
s
t
h
e
m
 
a
g
a
i
n
;
 
w
a
t
c
h
e
r
s
 
r
e
a
d
 
n
e
i
t
h
e
r
.
 
T
h
e
 
r
e
l
a
y
n
a
m
e
s
 
s
i
l
e
n
t
 
p
l
a
y
e
r
s
 
i
n
 
e
a
c
h
 
p
l
a
y
e
r
'
s
 
s
t
a
t
u
s
 
(
r
e
l
a
y
 
R
E
A
D
M
E
 
"
S
i
l
e
n
c
e
"
)
.
 
A
r
e
l
e
a
s
e
d
 
g
a
m
e
 
i
g
n
o
r
e
s
 
t
h
e
 
n
a
m
e
s
.
 
A
n
 
o
l
d
e
r
 
r
e
l
a
y
 
n
a
m
e
s
 
n
o
b
o
d
y
,
 
s
o
 
a
 
g
a
m
e
 
o
n
 
i
t
s
h
o
w
s
 
n
o
 
s
u
c
h
 
l
i
n
e
;
 
i
n
 
a
 
m
a
t
c
h
 
s
p
r
e
a
d
 
o
v
e
r
 
s
e
v
e
r
a
l
 
r
e
l
a
y
s
,
 
p
l
a
y
e
r
s
 
h
o
m
e
d
 
o
n
 
a
n
o
l
d
e
r
 
r
e
l
a
y
 
a
r
e
 
n
e
v
e
r
 
n
a
m
e
d
.
A
 
g
a
m
e
'
s
 
n
e
t
w
o
r
k
 
t
h
r
e
a
d
 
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
l
a
y
 
h
e
a
r
i
n
g
 
f
r
o
m
 
i
t
 
t
h
r
o
u
g
h
 
a
 
l
o
n
g
 
f
r
a
m
e
 
o
r
l
o
a
d
i
n
g
 
s
t
e
p
 
(
i
t
s
 
k
e
e
p
a
l
i
v
e
,
 
a
n
d
 
t
h
e
 
U
P
L
I
N
K
 
h
e
a
r
t
b
e
a
t
 
o
f
 
s
p
e
c
 
§
6
.
6
)
,
 
b
u
t
 
n
o
t
f
o
r
 
a
 
g
a
m
e
 
t
h
a
t
 
i
s
 
g
o
n
e
:
 
i
t
 
s
t
o
p
s
 
o
n
c
e
 
t
h
e
 
g
a
m
e
 
c
r
a
s
h
e
s
,
 
f
r
o
m
 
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
c
r
a
s
h
 
b
o
x
 
s
h
o
w
s
,
 
o
r
 
o
n
c
e
 
t
h
e
 
g
a
m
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
t
 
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
e
 
c
o
n
n
e
c
t
i
o
n
 
f
o
r
6
0
 
s
e
c
o
n
d
s
.
 
T
h
e
 
o
t
h
e
r
s
 
t
h
e
n
 
r
e
a
d
 
"
<
n
a
m
e
>
 
i
s
 
n
o
t
 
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
.
"
 
1
0
 
s
e
c
o
n
d
s
 
l
a
t
e
r
a
n
d
 
t
h
e
 
t
e
n
-
m
i
n
u
t
e
 
l
i
m
i
t
 
b
e
l
o
w
 
s
t
a
r
t
s
,
 
a
s
 
f
o
r
 
a
 
c
l
o
s
e
d
 
g
a
m
e
.
 
A
 
f
r
o
z
e
n
 
g
a
m
e
 
t
h
a
t
r
e
c
o
v
e
r
s
 
i
s
 
h
e
a
r
d
 
a
g
a
i
n
;
 
n
o
 
L
e
a
v
e
 
g
o
e
s
 
o
u
t
,
 
s
o
 
t
h
e
 
l
a
u
n
c
h
e
r
 
c
a
n
 
s
t
i
l
l
 
r
e
s
u
m
e
t
h
e
 
m
a
t
c
h
.
 
A
 
c
r
a
s
h
 
a
l
s
o
 
s
i
l
e
n
c
e
s
 
a
 
L
A
N
 
m
a
t
c
h
'
s
 
s
o
c
k
e
t
s
.
 
A
 
h
e
a
l
t
h
y
 
g
a
m
e
w
h
o
s
e
 
w
i
n
d
o
w
 
i
s
 
m
i
n
i
m
i
s
e
d
 
o
r
 
c
o
v
e
r
e
d
 
a
f
t
e
r
 
r
e
l
a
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
 
c
o
n
t
i
n
u
e
s
 
i
t
s
c
o
n
n
e
c
t
i
o
n
 
c
h
e
c
k
s
,
 
l
o
a
d
s
 
i
t
s
 
m
a
p
 
a
n
d
 
e
n
t
e
r
s
 
t
h
e
 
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
 
r
e
d
r
a
w
.
T
h
e
 
g
a
m
e
 
t
h
r
e
a
d
 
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
a
t
 
w
o
r
k
 
a
n
d
 
t
h
e
 
c
r
a
s
h
/
s
t
a
l
l
 
l
i
m
i
t
s
 
s
t
a
y
 
i
n
 
e
f
f
e
c
t
.
A
n
 
o
l
d
e
r
 
g
a
m
e
 
c
a
n
 
s
t
i
l
l
 
f
a
l
l
 
s
i
l
e
n
t
 
i
n
 
t
h
a
t
 
w
i
n
d
o
w
 
a
n
d
 
b
e
 
d
r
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
 
i
t
s
t
a
r
t
s
.
T
h
e
 
r
e
l
a
y
 
a
n
d
 
t
h
e
 
p
a
c
k
e
t
s
 
a
r
e
 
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
 
r
e
l
e
a
s
e
d
 
g
a
m
e
 
k
e
e
p
s
 
s
e
n
d
i
n
g
 
f
o
r
 
a
c
r
a
s
h
e
d
 
o
r
 
f
r
o
z
e
n
 
g
a
m
e
,
 
s
o
 
i
t
 
i
s
 
n
e
v
e
r
 
n
a
m
e
d
.
T
h
e
 
k
e
e
p
a
l
i
v
e
 
i
s
 
a
 
P
I
N
G
 
e
v
e
r
y
 
t
w
o
 
s
e
c
o
n
d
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
 
r
e
l
a
y
 
a
n
s
w
e
r
s
 
w
i
t
h
 
R
E
A
D
Y
.
A
n
 
e
s
t
a
b
l
i
s
h
e
d
 
c
o
n
n
e
c
t
i
o
n
 
t
h
a
t
 
t
r
a
d
e
d
 
o
t
h
e
r
 
p
a
c
k
e
t
s
 
b
o
t
h
 
w
a
y
s
 
w
i
t
h
i
n
 
t
h
o
s
e
 
t
w
o
s
e
c
o
n
d
s
 
s
k
i
p
s
 
i
t
:
 
i
n
 
a
 
m
a
t
c
h
 
t
h
e
 
g
a
m
e
'
s
 
U
P
L
I
N
K
s
 
a
n
d
 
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
 
p
u
s
h
e
s
 
a
l
r
e
a
d
y
k
e
e
p
 
e
a
c
h
 
e
n
d
 
h
e
a
r
i
n
g
 
t
h
e
 
o
t
h
e
r
,
 
a
n
d
 
t
h
e
 
r
e
l
a
y
 
t
r
e
a
t
s
 
e
v
e
r
y
 
p
a
c
k
e
t
 
o
f
 
a
c
o
n
n
e
c
t
i
o
n
 
a
s
 
i
t
 
d
o
e
s
 
a
 
P
I
N
G
.
 
T
h
e
 
k
e
e
p
a
l
i
v
e
'
s
 
o
w
n
 
p
a
c
k
e
t
s
 
d
o
 
n
o
t
 
c
o
u
n
t
,
 
s
o
 
a
c
o
n
n
e
c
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
 
e
l
s
e
 
t
o
 
s
a
y
 
p
i
n
g
s
 
e
v
e
r
y
 
t
w
o
 
s
e
c
o
n
d
s
,
 
a
n
d
 
o
n
e
 
t
h
a
t
f
a
l
l
s
 
q
u
i
e
t
 
w
i
t
h
i
n
 
f
o
u
r
.
 
T
h
e
 
r
e
l
a
y
 
a
n
d
 
t
h
e
 
p
a
c
k
e
t
s
 
a
r
e
 
u
n
c
h
a
n
g
e
d
;
 
a
 
r
e
l
e
a
s
e
d
g
a
m
e
 
p
i
n
g
s
 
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
 
m
a
t
c
h
e
s
 
a
s
 
w
e
l
l
,
 
a
n
d
 
b
o
t
h
 
k
i
n
d
s
 
p
l
a
y
 
i
n
 
o
n
e
 
r
o
o
m
.
A
f
t
e
r
 
t
e
n
 
m
i
n
u
t
e
s
 
o
f
 
s
i
l
e
n
c
e
 
t
h
e
 
r
e
l
a
y
 
r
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
l
a
y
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
 
s
a
m
e
 
s
t
r
e
a
m
.
 
A
 
g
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
a
d
 
n
o
 
a
n
s
w
e
r
 
f
r
o
m
 
t
h
e
 
r
e
l
a
y
 
f
o
r
 
t
h
a
t
l
o
n
g
,
 
a
n
d
 
1
5
 
s
e
c
o
n
d
s
 
m
o
r
e
,
 
r
e
l
e
a
s
e
s
 
i
t
s
 
r
e
l
a
y
 
r
o
u
t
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
 
n
o
t
h
i
n
g
 
m
o
r
e
:
i
t
s
 
p
l
a
c
e
 
i
s
 
g
o
n
e
,
 
a
n
d
 
a
 
g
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
e
t
 
l
a
p
s
e
d
 
g
e
t
s
 
n
o
 
a
n
s
w
e
r
 
t
h
a
t
 
s
a
y
s
 
s
o
.
A
 
m
a
t
c
h
 
t
h
e
 
r
e
l
a
y
 
o
r
d
e
r
s
 
t
h
e
n
 
e
n
d
s
 
w
i
t
h
 
t
h
e
 
g
a
m
e
-
s
e
r
v
e
r
 
c
o
n
n
e
c
t
i
o
n
 
m
e
s
s
a
g
e
,
 
a
l
s
o
o
n
e
 
p
e
r
s
o
n
'
s
 
w
h
o
 
w
a
t
c
h
e
s
 
A
I
 
p
l
a
y
;
 
a
n
y
 
o
t
h
e
r
 
o
n
e
-
h
u
m
a
n
 
m
a
t
c
h
 
p
l
a
y
s
 
o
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
r
e
l
a
y
.
 
L
i
k
e
 
a
 
n
a
t
i
v
e
 
l
o
s
t
 
c
o
n
n
e
c
t
i
o
n
,
 
a
 
r
e
m
o
v
a
l
 
f
o
r
 
s
i
l
e
n
c
e
d
e
s
t
r
o
y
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
'
s
 
H
o
u
s
e
 
a
n
d
 
s
h
o
w
s
 
"
c
o
n
n
e
c
t
i
o
n
 
l
o
s
t
"
;
 
a
 
p
l
a
y
e
r
 
w
h
o
 
q
u
i
t
s
 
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
r
o
u
g
h
 
E
X
I
T
.
 
W
h
i
l
e
 
R
e
c
o
n
n
e
c
t
i
n
g
,
 
t
h
e
 
r
e
l
a
y
 
c
a
n
n
o
t
 
s
e
q
u
e
n
c
e
 
t
h
a
t
 
E
X
I
T
,
 
s
o
a
 
c
o
n
f
i
r
m
e
d
 
A
b
o
r
t
 
M
i
s
s
i
o
n
 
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
 
o
n
c
e
 
t
h
e
 
r
e
l
a
y
 
h
a
s
 
b
e
e
n
 
s
i
l
e
n
t
 
f
o
r
t
h
r
e
e
 
s
e
c
o
n
d
s
;
 
t
h
e
 
c
l
i
e
n
t
'
s
 
r
e
l
a
y
 
L
e
a
v
e
,
 
o
r
 
e
l
s
e
 
t
h
a
t
 
s
i
l
e
n
c
e
,
 
r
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
l
a
y
e
r
.
 
S
i
l
e
n
c
e
 
t
h
a
t
 
l
o
n
g
,
 
e
x
p
l
i
c
i
t
 
L
e
a
v
e
,
 
j
o
i
n
i
n
g
 
a
n
o
t
h
e
r
 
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
 
o
n
 
t
h
e
 
s
a
m
e
 
r
e
l
a
y
,
 
o
r
 
t
h
e
 
m
a
t
c
h
'
s
 
f
i
n
a
l
 
f
r
a
m
e
 
a
f
t
e
r
 
2
4
 
h
o
u
r
s
 
o
f
 
p
l
a
y
 
e
n
d
s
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
.
 
T
h
e
 
r
e
l
a
y
r
e
m
a
i
n
s
 
r
e
q
u
i
r
e
d
 
f
o
r
 
p
r
o
g
r
e
s
s
.
A
 
c
l
o
s
e
d
 
d
e
s
k
t
o
p
 
g
a
m
e
 
f
i
r
s
t
 
s
e
n
d
s
 
t
h
e
 
r
e
l
a
y
 
i
t
s
 
L
e
a
v
e
 
a
n
d
 
t
h
e
 
l
o
b
b
y
 
i
t
s
 
`
f
i
n
i
s
h
`
,
w
a
i
t
i
n
g
 
u
p
 
t
o
 
t
h
r
e
e
 
s
e
c
o
n
d
s
 
f
o
r
 
t
h
e
m
.
 
A
 
p
r
o
c
e
s
s
 
t
h
a
t
 
l
e
f
t
 
a
 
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
 
L
e
a
v
e
 
(
a
c
r
a
s
h
,
 
a
 
c
l
o
s
e
d
 
b
r
o
w
s
e
r
 
t
a
b
,
 
o
r
 
a
 
c
l
o
s
e
d
 
g
a
m
e
 
w
h
o
s
e
 
L
e
a
v
e
 
d
i
d
 
n
o
t
 
a
r
r
i
v
e
 
i
n
 
t
i
m
e
)
 
c
a
n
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
i
t
h
i
n
 
t
h
a
t
 
s
i
l
e
n
c
e
 
l
i
m
i
t
.
 
T
h
e
 
l
a
u
n
c
h
e
r
 
r
e
c
e
i
v
e
s
 
a
 
f
r
e
s
h
 
`
[
R
e
l
a
y
]
`
s
e
c
t
i
o
n
 
w
i
t
h
 
`
R
e
s
u
m
e
P
i
n
g
s
`
,
 
t
h
e
 
t
i
m
i
n
g
 
v
e
c
t
o
r
 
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
 
s
t
a
r
t
e
d
 
w
i
t
h
,
 
a
n
d
`
R
e
s
u
m
e
C
u
r
s
o
r
`
,
 
t
h
e
 
e
n
d
 
o
f
 
t
h
e
 
l
o
b
b
y
 
e
v
e
n
t
s
 
t
h
a
t
 
p
r
o
c
e
s
s
 
a
l
r
e
a
d
y
 
c
o
n
s
u
m
e
d
.
 
T
h
e
 
n
e
w
p
r
o
c
e
s
s
 
s
k
i
p
s
 
t
h
e
 
s
t
a
r
t
 
b
a
r
r
i
e
r
s
,
 
l
o
a
d
s
 
t
h
e
 
s
a
m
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
 
r
e
p
o
r
t
i
n
g
 
p
r
o
g
r
e
s
s
 
t
o
t
h
e
 
o
t
h
e
r
s
,
 
a
n
d
 
r
e
a
d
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
r
e
a
m
 
f
r
o
m
 
s
e
q
u
e
n
c
e
 
1
 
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
 
c
a
t
c
h
-
u
p
.
 
I
t
l
e
a
r
n
s
 
i
t
s
 
b
a
t
c
h
 
c
o
u
n
t
e
r
 
f
r
o
m
 
t
h
a
t
 
s
t
r
e
a
m
,
 
s
o
 
i
t
 
s
u
b
m
i
t
s
 
n
o
t
h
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
 
w
o
r
l
d
 
h
a
s
c
a
u
g
h
t
 
u
p
;
 
l
o
c
a
l
 
o
r
d
e
r
s
 
g
i
v
e
n
 
u
n
t
i
l
 
t
h
e
n
 
a
r
e
 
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
 
v
o
i
c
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
 
T
h
e
 
r
e
l
a
y
 
r
e
f
u
s
e
s
 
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
 
w
o
r
l
d
,
 
b
u
i
l
d
 
o
r
 
r
u
l
e
s
 
a
s
 
a
n
 
a
g
r
e
e
m
e
n
t
 
m
i
s
m
a
t
c
h
.
A
b
o
r
t
 
M
i
s
s
i
o
n
 
d
u
r
i
n
g
 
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
 
l
e
a
v
e
s
 
a
s
 
i
t
 
d
o
e
s
 
w
h
i
l
e
 
R
e
c
o
n
n
e
c
t
i
n
g
.
#
#
#
 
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
 
r
e
p
l
a
y
s
A
u
t
h
o
r
e
d
 
m
a
t
c
h
e
s
 
r
e
c
o
r
d
 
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
b
l
e
 
J
S
O
N
 
r
e
p
l
a
y
s
 
i
n
 
`
r
e
p
l
a
y
s
/
`
,
o
f
f
l
i
n
e
 
s
k
i
r
m
i
s
h
e
s
 
a
g
a
i
n
s
t
 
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
s
 
i
n
c
l
u
d
e
d
.
A
 
r
e
p
l
a
y
 
i
s
 
w
r
i
t
t
e
n
 
w
h
e
n
 
i
t
s
 
m
a
t
c
h
 
e
n
d
s
 
o
r
 
t
h
e
 
g
a
m
e
 
c
l
o
s
e
s
,
 
a
n
d
 
a
l
s
o
 
w
h
e
n
 
a
n
i
n
t
e
r
n
a
l
 
e
r
r
o
r
 
(
a
 
p
a
n
i
c
)
 
c
l
o
s
e
s
 
t
h
e
 
g
a
m
e
;
 
t
h
e
 
f
o
l
d
e
r
 
k
e
e
p
s
 
t
h
e
 
n
e
w
e
s
t
 
2
0
.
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
r
e
p
l
a
y
 
<
r
e
p
l
a
y
.
j
s
o
n
>
 
-
-
r
a
2
-
d
i
r
 
<
r
e
t
a
i
l
-
d
i
r
e
c
t
o
r
y
>
`
 
o
p
e
n
s
 
r
e
a
d
-
o
n
l
y
p
l
a
y
b
a
c
k
 
w
i
t
h
 
c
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
s
 
a
n
d
 
E
s
c
a
p
e
 
t
o
 
c
l
o
s
e
.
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
r
e
p
l
a
y
-
v
e
r
i
f
y
 
<
r
e
p
l
a
y
.
j
s
o
n
>
 
-
-
r
a
2
-
d
i
r
 
<
r
e
t
a
i
l
-
d
i
r
e
c
t
o
r
y
>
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
s
 
t
h
e
a
c
c
e
p
t
e
d
 
l
a
u
n
c
h
 
a
n
d
 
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
 
w
i
t
h
o
u
t
 
c
o
n
n
e
c
t
i
n
g
t
o
 
t
h
e
 
l
o
b
b
y
.
 
S
t
a
r
t
u
p
 
v
e
r
s
i
o
n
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
 
b
y
t
e
s
,
 
s
e
e
d
 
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
 
s
t
a
t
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
.
 
P
l
a
y
b
a
c
k
 
c
h
e
c
k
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
e
d
 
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
.
 
K
e
e
p
 
a
 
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
p
 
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
e
d
 
l
o
g
i
c
a
l
 
p
a
t
h
 
u
n
d
e
r
 
`
c
a
m
p
a
i
g
n
s
/
<
s
e
r
i
e
s
>
/
`
.
 
W
h
e
n
 
n
a
m
e
s
c
o
l
l
i
d
e
,
 
t
h
e
 
l
o
a
d
e
r
 
c
h
o
o
s
e
s
 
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
 
c
o
p
y
 
b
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
e
d
 
d
i
g
e
s
t
.
 
F
o
r
r
e
c
o
r
d
i
n
g
s
 
w
i
t
h
 
a
 
b
a
r
e
 
m
a
p
 
f
i
l
e
n
a
m
e
,
 
t
h
e
 
l
a
u
n
c
h
e
r
 
c
a
n
 
u
s
e
 
a
n
 
e
x
a
c
t
 
S
H
A
-
2
5
6
m
a
t
c
h
 
f
r
o
m
 
t
h
e
 
r
e
p
l
a
y
 
d
i
r
e
c
t
o
r
y
 
o
r
 
i
t
s
 
p
a
r
e
n
t
.
 
G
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
s
,
 
s
o
l
o
 
c
a
m
p
a
i
g
n
s
 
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
d
 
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
e
g
m
e
n
t
s
 
l
a
c
k
 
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
g
n
o
s
t
i
c
 
s
t
a
r
t
u
p
.
`
-
-
r
e
p
l
a
y
-
v
e
r
i
f
y
`
 
u
s
e
s
 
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
s
.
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
 
J
S
O
N
 
c
h
e
c
k
s
 
t
h
e
 
l
o
g
 
a
n
d
 
s
t
a
r
t
u
p
 
v
e
r
s
i
o
n
s
 
b
e
f
o
r
e
 
d
e
c
o
d
i
n
g
 
t
h
e
 
b
o
d
y
.
S
a
v
e
 
a
 
n
e
w
 
r
e
c
o
r
d
i
n
g
 
a
f
t
e
r
 
u
p
g
r
a
d
i
n
g
 
f
r
o
m
 
a
n
 
i
n
c
o
m
p
a
t
i
b
l
e
 
v
e
r
s
i
o
n
.
 
T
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
 
n
a
t
i
v
e
 
r
e
p
l
a
y
 
f
o
r
m
a
t
 
h
a
s
 
i
t
s
 
o
w
n
 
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
 
r
u
l
e
s
.
 
[
C
a
m
p
a
i
g
n
r
e
p
l
a
y
 
c
o
m
m
a
n
d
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
#
r
e
p
l
a
y
-
a
-
p
l
a
y
e
d
-
s
t
a
g
e
)
F
r
e
s
h
 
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
 
g
a
m
e
s
 
a
l
s
o
 
s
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
-
r
e
p
a
i
r
 
M
a
p
G
e
n
 
R
N
G
 
f
r
o
m
 
t
h
e
a
g
r
e
e
d
 
m
a
t
c
h
 
s
e
e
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
 
r
e
t
a
i
n
i
n
g
 
e
a
c
h
 
p
l
a
y
e
r
'
s
 
e
a
r
l
i
e
r
 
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
 
o
r
b
r
i
d
g
e
-
r
e
p
a
i
r
 
h
i
s
t
o
r
y
;
 
o
n
 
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
 
t
h
i
s
 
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
 
c
u
r
s
o
r
 
t
h
e
 
m
a
p
'
s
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
 
l
e
f
t
.
 
T
h
e
 
c
u
r
s
o
r
 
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
 
w
o
r
l
d
 
h
a
s
h
 
t
h
e
 
s
t
a
r
t
 
a
g
r
e
e
m
e
n
t
 
c
o
m
p
a
r
e
s
,
s
o
 
a
 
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
 
s
t
o
p
s
 
t
h
e
 
s
t
a
r
t
;
 
t
h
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
 
d
o
e
s
 
n
o
t
 
i
n
c
l
u
d
e
 
i
t
.
R
e
j
o
i
n
i
n
g
 
a
n
d
 
w
a
t
c
h
i
n
g
 
r
e
b
u
i
l
d
 
t
h
i
s
 
s
a
m
e
 
s
t
a
r
t
 
b
e
f
o
r
e
 
r
e
p
l
a
y
i
n
g
 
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
h
i
s
t
o
r
y
.
 
O
f
f
l
i
n
e
 
g
a
m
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
 
c
u
r
s
o
r
 
o
v
e
r
 
f
r
o
m
 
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
 
g
a
m
e
 
a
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
g
a
m
e
 
d
o
e
s
,
 
b
u
t
 
r
i
g
h
t
 
a
f
t
e
r
 
a
 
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
 
t
h
a
t
 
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
'
s
 
r
e
s
e
e
d
e
d
 
c
u
r
s
o
r
,
n
o
t
 
t
h
e
 
o
n
e
 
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
 
g
a
m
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
 
k
e
p
t
.
 
T
h
i
s
 
a
d
d
s
 
n
o
p
a
c
k
e
t
 
f
i
e
l
d
s
;
 
o
l
d
e
r
 
b
u
i
l
d
s
 
a
r
e
 
r
e
f
u
s
e
d
 
b
y
 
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
 
b
u
i
l
d
 
c
h
e
c
k
,
 
a
n
d
 
a
r
o
l
l
b
a
c
k
 
r
e
s
t
o
r
e
s
 
t
h
a
t
 
b
u
i
l
d
'
s
 
e
a
r
l
i
e
r
 
r
e
t
e
n
t
i
o
n
 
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
s
.
|
 
R
e
s
p
o
n
s
i
b
i
l
i
t
y
 
|
 
A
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
w
n
e
r
 
|
|
-
-
-
|
-
-
-
|
|
 
P
e
n
d
i
n
g
 
a
n
d
 
s
c
h
e
d
u
l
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
 
c
o
m
m
a
n
d
s
,
 
n
a
t
i
v
e
 
e
v
e
n
t
 
d
i
s
p
a
t
c
h
 
|
 
`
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
_
q
u
e
u
e
`
,
 
`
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
n
e
t
w
o
r
k
_
c
o
m
m
a
n
d
s
`
 
|
|
 
E
v
e
n
t
 
c
o
m
p
r
e
s
s
i
o
n
/
d
e
c
o
m
p
r
e
s
s
i
o
n
 
a
n
d
 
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
 
c
a
c
h
e
s
 
|
 
`
n
e
t
:
:
e
v
e
n
t
_
p
a
c
k
e
t
`
 
|
|
 
P
a
c
k
e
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
i
o
n
,
 
c
u
m
u
l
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
s
 
a
n
d
 
p
e
e
r
 
f
r
a
m
e
 
p
r
o
g
r
e
s
s
 
|
 
`
n
e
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
_
e
x
c
h
a
n
g
e
`
 
|
|
 
S
h
a
r
e
d
 
r
e
l
i
a
b
l
e
 
s
e
n
d
 
q
u
e
u
e
,
 
r
e
t
r
a
n
s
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
 
r
e
s
p
o
n
s
e
-
t
i
m
e
 
h
i
s
t
o
r
y
 
|
 
`
n
e
t
:
:
r
e
l
i
a
b
l
e
`
 
|
|
 
G
l
o
b
a
l
 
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
 
m
e
s
s
a
g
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
,
 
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
s
 
a
n
d
 
r
e
t
i
r
e
m
e
n
t
 
|
 
`
n
e
t
:
:
g
l
o
b
a
l
`
 
|
|
 
U
D
P
 
s
o
c
k
e
t
s
,
 
d
a
t
a
g
r
a
m
 
c
h
e
c
k
s
u
m
,
 
r
e
t
a
i
n
e
d
 
r
a
w
 
s
e
n
d
 
a
t
t
e
m
p
t
s
 
a
n
d
 
t
h
e
 
c
l
i
e
n
t
 
r
e
l
a
y
 
r
o
u
t
e
 
(
s
e
s
s
i
o
n
,
 
r
e
n
e
w
a
l
,
 
L
e
a
v
e
,
 
a
b
s
e
n
c
e
 
r
e
l
e
a
s
e
,
 
o
r
d
e
r
i
n
g
 
i
n
b
o
x
)
 
|
 
`
n
e
t
:
:
u
d
p
`
 
|
|
 
S
t
a
r
t
u
p
 
a
g
r
e
e
m
e
n
t
,
 
n
a
t
i
v
e
 
s
e
n
d
 
c
a
d
e
n
c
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
 
w
a
i
t
;
 
o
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
 
a
s
s
e
m
b
l
y
,
 
i
t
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
 
t
h
e
 
c
h
e
c
k
s
 
t
h
a
t
 
e
n
d
 
t
h
e
 
m
a
t
c
h
 
|
 
`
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
`
 
|
|
 
C
e
r
t
i
f
i
e
d
 
o
n
l
i
n
e
 
c
l
o
c
k
,
 
i
m
m
u
t
a
b
l
e
 
c
o
m
m
a
n
d
 
h
i
s
t
o
r
y
 
a
n
d
 
b
o
u
n
d
e
d
 
p
u
s
h
/
r
e
p
l
a
y
 
d
e
l
i
v
e
r
y
 
|
 
`
v
e
r
a
2
0
k
-
r
e
l
a
y
-
p
r
o
t
o
c
o
l
`
 
|
|
 
L
o
c
a
l
 
a
d
a
p
t
i
v
e
 
p
l
a
y
o
u
t
 
a
n
d
 
b
o
u
n
d
e
d
 
c
a
t
c
h
-
u
p
 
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
 
|
 
`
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
`
 
|
|
 
L
A
N
 
p
a
c
k
e
t
 
l
a
y
o
u
t
s
 
a
n
d
 
s
e
t
u
p
 
p
a
y
l
o
a
d
 
f
r
a
m
i
n
g
 
|
 
`
n
e
t
:
:
l
a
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
`
 
|
|
 
P
a
r
t
i
c
i
p
a
n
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
,
 
a
d
m
i
t
t
e
d
 
e
n
d
p
o
i
n
t
s
 
a
n
d
 
l
a
u
n
c
h
 
s
t
a
t
e
 
|
 
`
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
 
|
|
 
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
 
f
r
a
m
e
-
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
 
(
`
B
0
4
4
7
4
`
)
 
a
n
d
 
i
t
s
 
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
 
g
a
t
e
 
|
 
`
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
_
q
u
e
u
e
:
:
F
r
a
m
e
C
h
e
c
k
s
u
m
S
t
a
t
e
`
,
 
h
e
l
d
 
b
y
 
`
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
`
 
|
|
 
D
i
s
c
o
v
e
r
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
,
 
p
h
y
s
i
c
a
l
 
L
A
N
 
l
o
b
b
y
/
s
e
t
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
 
h
o
s
t
'
s
 
o
p
t
i
o
n
s
 
|
 
`
a
p
p
:
:
l
a
n
_
s
e
r
v
i
c
e
`
 
|
|
 
O
n
l
i
n
e
 
s
e
s
s
i
o
n
,
 
l
o
b
b
y
 
a
n
d
 
r
e
l
a
y
-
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
d
a
p
t
e
r
 
|
 
`
a
p
p
:
:
s
h
e
l
l
_
w
o
l
:
:
l
i
v
e
_
s
e
r
v
i
c
e
`
 
|
|
 
S
h
a
r
e
d
 
m
a
p
 
s
o
u
r
c
e
,
 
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
t
a
g
i
n
g
 
a
n
d
 
v
e
r
i
f
i
e
d
 
t
r
a
n
s
f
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
 
|
 
`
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
`
,
 
`
a
p
p
:
:
s
h
e
l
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
s
e
t
u
p
:
:
m
a
p
s
`
 
|
|
 
S
e
t
u
p
 
U
I
,
 
m
a
p
 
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
 
p
e
n
d
i
n
g
 
h
a
n
d
o
f
f
 
|
 
`
a
p
p
:
:
s
h
e
l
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
s
e
t
u
p
`
 
|
|
 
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
 
a
n
d
 
p
o
s
t
-
L
o
g
i
c
 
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
 
|
 
`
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
t
i
c
k
`
 
a
n
d
 
`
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
`
 
|
|
 
C
o
n
n
e
c
t
i
o
n
 
d
i
a
l
o
g
s
,
 
v
o
t
e
s
 
a
n
d
 
p
a
r
t
i
c
i
p
a
n
t
 
c
l
e
a
n
u
p
 
|
 
`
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
`
 
|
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
 
n
e
v
e
r
 
r
e
a
d
s
 
a
 
s
o
c
k
e
t
.
 
T
h
e
 
a
p
p
 
l
e
n
d
s
 
t
h
e
 
t
r
a
n
s
p
o
r
t
-
b
a
c
k
e
d
 
c
o
m
m
a
n
d
b
o
u
n
d
a
r
y
 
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
 
a
t
 
t
h
e
 
e
s
t
a
b
l
i
s
h
e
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
 
q
u
e
u
e
 
p
h
a
s
e
.
 
A
 
p
e
n
d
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
 
w
a
i
t
 
s
a
v
e
s
 
t
h
e
 
p
o
s
t
-
L
o
g
i
c
 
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
;
 
r
e
s
u
m
i
n
g
 
i
t
 
d
o
e
s
 
n
o
t
 
r
e
p
e
a
t
 
L
o
g
i
c
o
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
.
 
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
 
a
n
d
 
l
o
c
a
l
 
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
 
d
o
 
n
o
t
 
s
e
l
e
c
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
 
u
p
d
a
t
e
 
o
r
d
e
r
.
A
n
 
o
n
l
i
n
e
 
r
o
o
m
 
a
l
l
o
w
s
 
f
i
v
e
 
m
i
n
u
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
 
p
r
o
g
r
e
s
s
 
o
n
 
a
 
m
a
p
 
u
p
l
o
a
d
 
o
r
 
d
o
w
n
l
o
a
d
.
E
a
c
h
 
a
c
c
e
p
t
e
d
 
c
h
u
n
k
 
r
e
n
e
w
s
 
t
h
e
 
t
i
m
e
r
.
 
A
 
g
u
e
s
t
 
w
h
o
s
e
 
d
o
w
n
l
o
a
d
 
f
a
i
l
s
 
c
a
n
 
c
h
o
o
s
e
 
R
e
t
r
y
i
n
 
t
h
e
 
r
o
o
m
 
t
o
 
c
h
e
c
k
 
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
 
m
a
p
 
a
g
a
i
n
 
a
n
d
 
f
e
t
c
h
 
i
t
 
f
r
o
m
 
t
h
e
 
b
e
g
i
n
n
i
n
g
 
i
f
 
n
e
e
d
e
d
.
M
a
p
 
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
 
a
n
d
 
r
e
a
d
i
n
e
s
s
 
s
t
i
l
l
 
g
a
t
e
 
t
h
e
 
s
t
a
r
t
.
 
T
h
i
s
 
u
s
e
s
 
t
h
e
 
s
a
m
e
 
r
e
q
u
e
s
t
s
 
a
s
t
h
e
 
f
i
r
s
t
 
d
o
w
n
l
o
a
d
.
 
E
a
r
l
i
e
r
 
g
u
e
s
t
s
 
c
a
n
 
r
e
j
o
i
n
 
t
o
 
t
r
y
 
a
g
a
i
n
.
T
h
e
 
s
e
r
v
i
c
e
 
r
e
t
a
i
n
s
 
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
t
u
p
 
t
r
a
f
f
i
c
 
i
n
 
t
h
e
 
g
l
o
b
a
l
 
r
e
c
e
i
v
e
 
q
u
e
u
e
 
d
u
r
i
n
g
t
h
e
 
a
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
o
b
b
y
-
t
o
-
s
e
t
u
p
 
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
.
 
L
o
a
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
s
 
t
h
e
 
f
r
o
z
e
n
 
s
e
t
u
p
,
s
o
 
t
h
a
t
 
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
 
g
u
a
r
d
 
d
o
e
s
 
n
o
t
 
b
l
o
c
k
 
l
o
a
d
i
n
g
 
p
r
o
g
r
e
s
s
.
 
R
o
w
 
b
i
n
d
i
n
g
s
 
a
n
d
p
a
r
t
i
c
i
p
a
n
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
:
 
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
 
h
u
m
a
n
 
r
o
w
 
s
e
n
d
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
k
i
c
k
,
 
w
h
i
l
e
 
i
t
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
 
r
e
m
o
v
e
s
 
t
h
e
 
a
d
m
i
t
t
e
d
 
p
a
r
t
i
c
i
p
a
n
t
 
a
n
d
 
e
n
d
p
o
i
n
t
.
I
n
 
V
E
R
A
'
s
 
r
o
o
m
s
 
t
h
e
 
h
o
s
t
'
s
 
o
w
n
 
k
i
c
k
 
a
l
s
o
 
k
e
e
p
s
 
t
h
a
t
 
a
d
d
r
e
s
s
 
a
n
d
 
n
a
m
e
 
o
u
t
 
f
o
r
 
f
i
v
e
m
i
n
u
t
e
s
:
 
t
h
e
i
r
 
j
o
i
n
s
 
g
e
t
 
t
h
e
 
V
E
R
A
-
o
n
l
y
 
d
e
n
i
a
l
 
r
e
a
s
o
n
 
9
,
 
s
h
o
w
n
 
a
s
 
t
h
e
 
j
o
i
n
 
b
a
n
.
A
 
L
A
N
 
h
o
s
t
 
s
e
n
d
s
 
i
t
s
 
f
u
l
l
 
o
p
t
i
o
n
s
 
a
n
d
 
i
t
s
 
r
o
s
t
e
r
 
a
s
 
V
S
3
1
 
s
e
t
u
p
 
p
a
y
l
o
a
d
s
,
 
s
p
l
i
t
 
o
v
e
r
t
h
e
 
r
e
l
i
a
b
l
e
 
g
l
o
b
a
l
 
c
h
a
n
n
e
l
 
(
`
n
e
t
:
:
l
a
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
:
:
e
x
t
e
n
d
e
d
_
s
e
t
u
p
`
)
,
 
i
n
 
p
l
a
c
e
 
o
f
 
g
a
m
e
m
d
'
s
o
p
t
i
o
n
s
 
t
e
x
t
 
(
`
0
x
0
0
5
D
B
B
6
0
`
)
 
a
n
d
 
r
o
s
t
e
r
 
p
a
c
k
e
t
.
 
T
h
e
 
o
p
t
i
o
n
s
 
a
r
e
 
a
 
J
S
O
N
 
e
n
v
e
l
o
p
e
 
w
i
t
h
`
a
g
r
e
e
m
e
n
t
`
,
 
`
c
u
r
r
e
n
t
_
s
p
e
e
d
`
,
 
`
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
`
,
 
`
a
d
m
i
s
s
i
o
n
s
`
,
 
a
n
d
 
`
b
o
d
y
`
.
 
T
h
e
 
b
o
d
y
u
s
e
s
 
`
k
i
n
d
:
 
"
s
t
o
c
k
"
`
 
a
n
d
 
c
a
r
r
i
e
s
 
`
r
a
n
d
o
m
_
m
a
p
`
 
a
n
d
 
`
r
o
o
m
`
.
 
T
h
e
 
s
t
o
c
k
 
r
o
o
m
 
h
o
l
d
s
 
t
h
e
s
e
e
d
,
 
s
e
t
u
p
 
o
p
t
i
o
n
s
,
 
m
o
d
e
,
 
m
a
p
 
a
n
d
 
m
e
t
a
d
a
t
a
,
 
e
a
c
h
 
p
l
a
y
e
r
'
s
 
s
i
d
e
,
 
c
o
l
o
u
r
,
 
s
t
a
r
t
 
a
n
d
 
t
e
a
m
b
y
 
n
a
m
e
,
 
a
n
d
 
e
v
e
r
y
 
r
o
w
'
s
 
A
I
 
w
o
r
d
s
.
 
A
 
g
u
e
s
t
 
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
 
e
n
v
e
l
o
p
e
 
t
o
 
i
t
s
 
a
d
m
i
t
t
e
d
p
a
r
t
i
c
i
p
a
n
t
s
 
a
n
d
 
r
e
a
p
p
l
i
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
 
T
y
p
e
3
 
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
a
m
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
 
e
p
o
c
h
 
a
n
d
r
e
v
i
s
i
o
n
 
(
`
a
p
p
:
:
l
a
n
_
s
e
r
v
i
c
e
:
:
o
p
t
i
o
n
s
`
)
.
T
h
e
 
b
u
i
l
d
 
a
g
r
e
e
m
e
n
t
 
i
d
e
n
t
i
f
i
e
s
 
t
h
e
 
e
n
v
e
l
o
p
e
 
r
e
v
i
s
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
s
o
u
r
c
e
-
d
e
r
i
v
e
d
 
b
u
i
l
d
 
i
d
e
n
t
i
t
y
.
 
M
i
x
e
d
 
b
u
i
l
d
s
 
a
r
e
 
r
e
f
u
s
e
d
 
a
t
 
j
o
i
n
 
w
i
t
h
 
r
e
a
s
o
n
 
8
,
 
s
o
 
a
g
u
e
s
t
 
r
e
a
d
s
 
o
p
t
i
o
n
s
 
o
n
l
y
 
f
r
o
m
 
i
t
s
 
o
w
n
 
b
u
i
l
d
.
 
A
n
 
i
n
v
a
l
i
d
 
r
o
o
m
 
u
p
d
a
t
e
,
 
o
n
e
 
t
h
a
t
 
n
a
m
e
s
a
n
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
 
i
n
c
l
u
d
e
d
,
 
u
s
e
s
 
`
V
E
R
A
:
L
a
n
O
p
t
i
o
n
s
I
n
v
a
l
i
d
`
 
a
n
d
 
e
n
d
s
 
t
h
a
t
 
s
e
t
u
p
.
 
A
f
t
e
r
 
a
r
o
l
l
b
a
c
k
,
 
t
w
o
 
g
a
m
e
s
 
r
u
n
n
i
n
g
 
t
h
e
 
e
a
r
l
i
e
r
 
b
u
i
l
d
 
e
x
c
h
a
n
g
e
 
i
t
s
 
e
a
r
l
i
e
r
 
l
a
y
o
u
t
.
 
T
h
e
l
o
b
b
y
,
 
r
e
l
a
y
,
 
a
n
d
 
V
S
3
1
 
f
r
a
g
m
e
n
t
 
f
r
a
m
i
n
g
 
k
e
e
p
 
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
 
f
o
r
m
a
t
s
.
W
h
e
n
 
a
 
r
o
o
m
 
m
e
m
b
e
r
 
v
i
s
i
t
s
 
t
h
e
 
p
u
b
l
i
c
 
l
o
b
b
y
 
a
n
d
 
j
o
i
n
s
 
a
n
o
t
h
e
r
 
g
a
m
e
,
 
t
h
e
 
c
l
i
e
n
t
a
s
k
s
 
t
h
e
 
l
o
b
b
y
 
t
o
 
a
d
m
i
t
 
t
h
e
m
 
d
i
r
e
c
t
l
y
.
 
A
 
w
r
o
n
g
 
p
a
s
s
w
o
r
d
,
 
a
 
f
u
l
l
 
r
o
o
m
 
o
r
 
a
c
l
o
s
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
 
l
e
a
v
e
s
 
t
h
e
i
r
 
o
r
i
g
i
n
a
l
 
s
e
a
t
,
 
h
o
s
t
 
a
n
d
 
s
e
t
t
i
n
g
s
 
i
n
t
a
c
t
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
 
j
o
i
n
 
m
o
v
e
s
 
t
h
e
m
 
o
n
c
e
.
 
A
 
l
o
s
t
 
r
e
p
l
y
 
r
e
t
r
i
e
s
 
t
h
e
 
s
a
m
e
 
c
o
m
m
a
n
d
 
I
D
.
E
a
r
l
i
e
r
 
c
l
i
e
n
t
s
 
l
e
a
v
e
 
f
i
r
s
t
;
 
a
 
l
o
b
b
y
 
w
i
t
h
o
u
t
 
v
i
s
i
t
s
 
n
e
v
e
r
 
o
f
f
e
r
s
 
t
h
i
s
 
s
w
i
t
c
h
.
T
h
e
 
g
a
m
e
,
 
l
o
b
b
y
 
a
n
d
 
r
e
l
a
y
 
e
x
c
h
a
n
g
e
 
t
h
e
 
s
a
m
e
 
m
e
s
s
a
g
e
s
.
I
n
 
V
E
R
A
 
O
n
l
i
n
e
 
g
a
m
e
 
r
o
o
m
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
 
s
e
n
d
s
 
r
a
n
k
 
b
a
d
g
e
s
 
a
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
 
j
o
i
n
.
 
T
h
e
n
e
w
c
o
m
e
r
 
s
e
e
s
 
t
h
e
 
r
o
o
m
'
s
 
b
a
d
g
e
s
,
 
a
n
d
 
e
v
e
r
y
o
n
e
 
a
l
r
e
a
d
y
 
t
h
e
r
e
 
s
e
e
s
 
t
h
e
 
n
e
w
c
o
m
e
r
'
s
 
b
a
d
g
e
a
s
 
t
h
e
i
r
 
n
a
m
e
 
a
p
p
e
a
r
s
.
 
R
e
l
e
a
s
e
d
 
c
l
i
e
n
t
s
 
u
s
e
 
t
h
e
 
s
a
m
e
 
l
a
d
d
e
r
 
m
e
s
s
a
g
e
s
.
 
A
f
t
e
r
 
a
 
l
o
b
b
y
r
o
l
l
b
a
c
k
 
t
h
e
 
b
a
d
g
e
 
a
r
r
i
v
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
l
i
e
n
t
'
s
 
u
s
u
a
l
 
l
o
o
k
u
p
.
 
[
L
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
#
r
a
n
k
e
d
-
g
a
m
e
s
)
A
 
V
E
R
A
 
r
o
o
m
'
s
 
T
e
a
m
s
 
c
o
u
n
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
 
i
t
s
 
h
o
s
t
 
s
e
t
s
,
 
t
r
a
v
e
l
s
 
w
i
t
h
 
t
h
e
 
h
o
s
t
'
s
 
o
p
t
i
o
n
s
:
o
n
l
i
n
e
 
a
s
 
`
l
a
u
n
c
h
.
o
p
t
i
o
n
s
.
t
e
a
m
s
`
 
(
[
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
)
)
,
 
o
n
 
L
A
N
 
a
s
`
b
o
d
y
.
r
o
o
m
.
o
p
t
i
o
n
s
.
t
e
a
m
s
`
.
 
W
i
t
h
 
i
t
 
s
e
t
,
 
t
h
e
 
h
o
s
t
 
k
e
e
p
s
 
e
v
e
r
y
 
s
e
a
t
e
d
 
p
l
a
y
e
r
 
o
n
 
o
n
e
 
o
f
 
t
h
e
r
o
o
m
'
s
 
t
e
a
m
s
,
 
s
o
 
g
u
e
s
t
s
 
o
n
l
y
 
s
h
o
w
 
w
h
a
t
 
t
h
e
 
h
o
s
t
 
s
e
n
d
s
.
 
A
 
L
A
N
 
g
u
e
s
t
 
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
 
T
e
a
m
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
 
a
t
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
.
 
O
n
l
i
n
e
,
 
a
n
 
o
l
d
e
r
 
g
u
e
s
t
 
c
a
n
n
o
t
r
e
a
d
 
t
h
e
 
h
o
s
t
'
s
 
o
p
t
i
o
n
s
 
w
h
i
l
e
 
T
e
a
m
s
 
i
s
 
s
e
t
 
a
n
d
 
s
a
y
s
 
t
h
e
 
u
p
d
a
t
e
 
w
a
s
 
i
n
v
a
l
i
d
,
 
i
n
 
a
 
r
o
o
m
t
h
a
t
 
c
a
n
n
o
t
 
s
t
a
r
t
,
 
s
i
n
c
e
 
i
t
s
 
p
l
a
y
e
r
s
'
 
v
e
r
s
i
o
n
s
 
d
i
f
f
e
r
.
 
A
 
l
o
b
b
y
 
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
 
T
e
a
m
s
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
 
f
i
e
l
d
;
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
t
h
e
n
 
t
u
r
n
s
 
T
e
a
m
s
 
O
f
f
,
 
s
a
y
s
 
s
o
 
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
s
 
o
p
t
i
o
n
s
a
g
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
 
i
t
.
 
A
 
l
o
b
b
y
 
t
h
a
t
 
l
i
s
t
s
 
m
a
t
c
h
e
s
 
t
o
 
w
a
t
c
h
 
a
l
r
e
a
d
y
 
s
u
p
p
o
r
t
s
 
T
e
a
m
s
,
 
t
h
e
 
q
u
e
u
e
a
n
d
 
t
h
e
 
r
o
o
m
 
r
u
l
e
s
.
 
A
 
r
e
f
u
s
a
l
 
f
r
o
m
 
i
t
 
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
e
t
t
i
n
g
s
 
i
n
 
p
l
a
c
e
.
 
T
h
e
 
h
o
s
t
 
c
h
e
c
k
s
 
t
h
e
m
a
p
 
h
a
s
 
e
n
o
u
g
h
 
s
t
a
r
t
s
 
f
o
r
 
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
 
t
e
a
m
s
,
 
p
e
o
p
l
e
 
a
n
d
 
A
I
 
b
e
f
o
r
e
 
p
u
b
l
i
s
h
i
n
g
,
 
s
o
 
t
h
e
y
c
a
n
 
c
h
a
n
g
e
 
t
h
e
 
m
a
p
 
o
r
 
t
h
e
 
s
e
a
t
s
 
w
h
i
l
e
 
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
i
r
 
r
o
o
m
 
s
e
t
t
i
n
g
s
.
 
A
 
r
o
o
m
 
h
a
s
 
2
 
t
o
 
1
5
teams, named A to O.
I
n
 
a
 
V
E
R
A
 
r
o
o
m
 
w
h
o
s
e
 
m
o
d
e
 
h
a
s
 
t
e
a
m
s
 
a
n
d
 
T
e
a
m
s
 
s
e
t
,
 
p
e
o
p
l
e
 
p
l
a
y
 
o
n
l
y
 
o
n
 
a
 
t
e
a
m
.
 
A
 
n
e
w
c
o
m
e
r
c
o
m
e
s
 
i
n
 
w
a
t
c
h
i
n
g
 
w
h
i
l
e
 
a
 
s
p
e
c
t
a
t
o
r
 
s
e
a
t
 
i
s
 
o
p
e
n
 
a
n
d
 
t
a
k
e
s
 
a
 
s
e
a
t
 
w
i
t
h
 
a
 
t
e
a
m
 
h
e
a
d
e
r
'
s
J
o
i
n
;
 
a
 
g
u
e
s
t
 
w
h
o
 
p
i
c
k
s
 
n
o
 
t
e
a
m
 
w
a
t
c
h
e
s
 
i
n
s
t
e
a
d
,
 
a
n
d
 
w
i
t
h
 
n
o
 
s
p
e
c
t
a
t
o
r
 
s
e
a
t
 
o
p
e
n
 
t
h
e
h
o
s
t
 
s
e
a
t
s
 
a
 
n
e
w
c
o
m
e
r
 
o
n
 
t
h
e
 
t
e
a
m
 
w
i
t
h
 
t
h
e
 
f
e
w
e
s
t
 
p
l
a
y
e
r
s
.
 
W
i
t
h
 
T
e
a
m
s
 
O
f
f
 
t
h
e
 
r
o
o
m
 
i
s
o
n
e
 
b
o
x
 
w
i
t
h
o
u
t
 
a
 
c
a
p
t
i
o
n
,
 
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
,
 
a
n
d
 
s
e
a
t
s
 
n
e
w
c
o
m
e
r
s
 
a
s
 
g
a
m
e
m
d
 
d
o
e
s
:
 
t
u
r
n
i
n
g
T
e
a
m
s
 
O
f
f
 
t
a
k
e
s
 
e
v
e
r
y
 
p
l
a
y
e
r
 
a
n
d
 
A
I
 
o
f
f
 
t
h
e
i
r
 
t
e
a
m
,
 
t
h
e
 
T
e
a
m
 
l
i
s
t
s
 
c
l
o
s
e
 
a
n
d
 
t
h
e
 
h
o
s
t
k
e
e
p
s
 
a
 
g
u
e
s
t
'
s
 
t
e
a
m
 
p
i
c
k
 
o
f
f
 
a
 
t
e
a
m
.
 
N
o
t
h
i
n
g
 
n
e
w
 
t
r
a
v
e
l
s
:
 
g
u
e
s
t
s
 
s
e
n
d
 
t
h
e
i
r
 
p
i
c
k
s
 
a
s
 
b
e
f
o
r
e
,
 
a
n
d
 
a
 
r
e
l
e
a
s
e
d
 
g
u
e
s
t
,
 
w
h
o
s
e
t
e
a
m
 
h
e
a
d
e
r
s
 
h
a
v
e
 
J
o
i
n
 
t
o
o
,
 
t
a
k
e
s
 
a
 
s
e
a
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
 
A
n
 
o
l
d
e
r
 
h
o
s
t
 
s
t
i
l
l
 
s
e
a
t
s
 
a
n
e
w
c
o
m
e
r
 
o
n
 
n
o
 
t
e
a
m
;
 
a
 
n
e
w
e
r
 
g
u
e
s
t
 
l
i
s
t
s
 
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
 
u
n
d
e
r
 
a
 
N
o
 
t
e
a
m
 
h
e
a
d
e
r
 
w
i
t
h
o
u
t
J
o
i
n
.
 
A
 
r
o
l
l
b
a
c
k
 
s
e
a
t
s
 
n
e
w
c
o
m
e
r
s
 
a
s
 
b
e
f
o
r
e
.
W
i
t
h
 
T
e
a
m
s
 
s
e
t
 
t
h
e
 
m
a
p
 
d
o
e
s
 
n
o
t
 
l
i
m
i
t
 
w
h
o
 
p
l
a
y
s
,
 
o
n
l
y
 
t
h
e
 
r
o
o
m
'
s
 
M
a
x
 
p
l
a
y
e
r
s
 
d
o
e
s
,
 
s
o
 
n
o
t
e
a
m
 
i
s
 
e
v
e
r
 
f
u
l
l
:
 
a
 
t
e
a
m
'
s
 
p
e
o
p
l
e
 
s
h
a
r
e
 
i
t
s
 
b
a
s
e
s
 
w
h
e
r
e
 
t
h
e
 
m
a
p
 
r
u
n
s
 
o
u
t
 
o
f
 
s
t
a
r
t
s
(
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
s
h
a
r
e
s
_
b
a
s
e
s
`
)
.
 
P
e
o
p
l
e
 
a
n
d
 
A
I
 
p
a
s
t
 
t
h
e
 
m
a
p
'
s
 
s
e
a
t
s
 
s
i
t
 
i
n
 
t
h
e
r
o
o
m
'
s
 
s
p
a
r
e
 
r
o
w
s
.
 
T
h
e
 
h
o
s
t
'
s
 
L
A
N
 
o
p
t
i
o
n
s
 
c
a
r
r
y
 
a
l
l
 
t
h
i
r
t
y
 
A
I
 
r
o
w
s
 
o
n
 
a
n
y
 
m
a
p
,
 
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
 
t
e
x
t
 
c
a
r
r
i
e
s
 
e
i
g
h
t
 
f
o
r
 
a
 
m
a
p
 
o
f
 
u
p
 
t
o
 
e
i
g
h
t
 
p
l
a
y
e
r
s
;
 
a
 
g
u
e
s
t
 
o
f
 
a
n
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
 
i
s
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
.
 
A
t
 
S
t
a
r
t
 
G
a
m
e
,
 
T
e
a
m
 
S
t
a
r
t
s
 
g
i
v
e
s
e
a
c
h
 
t
e
a
m
 
a
 
s
t
a
r
t
 
a
n
d
 
t
h
e
 
s
p
a
r
e
 
s
t
a
r
t
s
 
t
o
 
t
h
e
 
t
e
a
m
s
 
w
i
t
h
 
t
h
e
 
m
o
s
t
 
p
l
a
y
e
r
s
 
f
o
r
 
e
a
c
h
;
 
a
t
e
a
m
'
s
 
p
e
o
p
l
e
 
o
n
 
o
n
e
 
s
t
a
r
t
 
s
h
a
r
e
 
i
t
s
 
H
o
u
s
e
,
 
a
s
 
p
l
a
y
e
r
s
 
w
h
o
 
p
i
c
k
 
t
h
e
 
s
a
m
e
 
s
t
a
r
t
 
d
o
,
 
a
n
d
e
a
c
h
 
A
I
 
t
h
e
r
e
 
s
t
a
r
t
s
 
i
n
 
i
t
s
 
o
w
n
 
H
o
u
s
e
 
b
e
s
i
d
e
 
t
h
e
m
,
 
i
t
s
 
u
n
i
t
s
 
o
n
 
t
h
e
 
c
e
l
l
s
 
n
e
a
r
b
y
(
`
S
k
i
r
m
i
s
h
L
a
u
n
c
h
S
e
s
s
i
o
n
:
:
s
h
a
r
e
s
_
b
a
s
e
s
`
)
.
 
T
h
e
 
m
a
p
 
t
h
e
n
 
n
e
e
d
s
 
a
 
s
t
a
r
t
 
f
o
r
 
e
a
c
h
 
t
e
a
m
.
T
u
r
n
i
n
g
 
T
e
a
m
s
 
O
f
f
,
 
o
r
 
p
i
c
k
i
n
g
 
a
 
m
a
p
 
o
r
 
m
o
d
e
 
w
i
t
h
 
f
e
w
e
r
 
s
e
a
t
s
,
 
m
a
k
e
s
 
t
h
e
 
p
e
o
p
l
e
 
p
a
s
t
 
t
h
e
s
e
a
t
s
 
w
a
t
c
h
 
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
 
l
e
a
v
e
 
t
h
e
 
r
o
o
m
,
 
a
n
d
 
t
h
e
 
A
I
 
t
h
e
r
e
 
l
e
a
v
e
.
 
N
o
t
h
i
n
g
 
n
e
w
 
t
r
a
v
e
l
s
:
 
t
h
e
h
o
s
t
'
s
 
o
p
t
i
o
n
s
 
c
a
r
r
y
 
e
a
c
h
 
p
l
a
y
e
r
'
s
 
r
o
w
 
a
n
d
 
s
t
a
r
t
 
a
s
 
b
e
f
o
r
e
,
 
a
n
d
 
a
 
r
o
o
m
 
o
f
 
m
i
x
e
d
 
v
e
r
s
i
o
n
s
c
a
n
n
o
t
 
s
t
a
r
t
.
 
O
n
l
i
n
e
 
t
h
e
 
l
o
b
b
y
 
c
h
e
c
k
s
 
t
h
e
 
m
a
p
'
s
 
s
t
a
r
t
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
 
b
a
s
e
s
 
t
h
e
 
r
o
o
m
 
n
e
e
d
s
,
a
n
d
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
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
 
c
o
u
n
t
 
b
e
f
o
r
e
 
i
t
 
p
u
b
l
i
s
h
e
s
 
a
n
d
 
s
a
y
s
 
t
h
e
 
m
a
p
 
i
s
 
t
o
o
s
m
a
l
l
 
(
[
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
)
)
.
 
A
 
l
o
b
b
y
 
r
o
l
l
e
d
 
b
a
c
k
 
p
a
s
t
 
t
h
i
s
 
i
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
W
a
t
c
h
i
n
g
 
a
s
 
w
e
l
l
,
 
a
n
d
 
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
 
h
o
s
t
'
s
 
o
p
t
i
o
n
s
 
o
n
c
e
 
m
o
r
e
 
p
e
o
p
l
e
 
a
n
d
 
A
I
 
p
l
a
y
 
t
h
a
n
 
t
h
e
m
a
p
 
h
a
s
 
s
e
a
t
s
;
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
t
h
e
n
 
d
r
o
p
s
 
t
h
e
 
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
,
 
t
h
e
 
h
o
s
t
 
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
q
u
e
u
e
,
 
t
h
e
n
 
T
e
a
m
s
,
 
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
 
a
n
d
 
s
a
y
i
n
g
 
s
o
 
e
a
c
h
 
t
i
m
e
,
 
a
f
t
e
r
 
w
h
i
c
h
 
t
h
e
 
p
e
o
p
l
e
 
p
a
s
t
 
t
h
e
s
e
a
t
s
 
w
a
t
c
h
.
 
A
 
r
o
l
l
b
a
c
k
 
o
f
 
t
h
e
 
g
a
m
e
 
s
e
a
t
s
 
n
o
 
m
o
r
e
 
p
l
a
y
e
r
s
 
t
h
a
n
 
t
h
e
 
m
a
p
 
h
a
s
 
s
t
a
r
t
s
.
A
I
 
p
l
a
y
 
i
n
 
a
 
V
E
R
A
 
r
o
o
m
 
w
h
i
l
e
 
p
e
o
p
l
e
 
w
a
t
c
h
,
 
u
n
l
i
k
e
 
i
n
 
g
a
m
e
m
d
'
s
 
r
o
o
m
 
(
`
0
x
5
E
C
9
F
0
`
'
s
T
X
T
_
N
O
_
A
I
_
W
I
T
H
_
O
B
S
E
R
V
E
R
,
 
a
n
d
 
W
O
L
'
s
 
T
X
T
_
N
O
_
A
I
_
O
B
S
E
R
V
A
T
I
O
N
 
a
t
 
S
t
a
r
t
 
G
a
m
e
)
:
 
t
h
e
 
h
o
s
t
 
k
e
e
p
s
t
h
e
 
s
p
e
c
t
a
t
o
r
 
s
e
a
t
 
o
p
e
n
 
w
i
t
h
 
A
I
 
i
n
 
t
h
e
 
r
o
o
m
,
 
a
n
d
 
a
 
g
u
e
s
t
 
m
a
y
 
w
a
t
c
h
 
b
e
s
i
d
e
 
t
h
e
m
.
 
N
o
t
h
i
n
g
 
n
e
w
t
r
a
v
e
l
s
.
 
A
 
l
o
b
b
y
 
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
 
t
h
i
s
 
r
e
f
u
s
e
s
 
t
o
 
s
t
a
r
t
 
s
u
c
h
 
a
 
g
a
m
e
,
 
a
n
d
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
s
a
y
s
t
h
e
 
m
a
t
c
h
 
c
o
u
l
d
 
n
o
t
 
s
t
a
r
t
.
 
A
n
 
o
l
d
e
r
 
h
o
s
t
 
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
 
r
u
l
e
,
 
a
n
d
 
a
 
r
o
l
l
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
a
g
a
i
n
.
A
 
V
E
R
A
 
r
o
o
m
'
s
 
M
a
x
 
p
l
a
y
e
r
s
 
c
o
u
n
t
s
 
e
v
e
r
y
o
n
e
 
i
n
 
i
t
,
 
p
l
a
y
e
r
s
 
a
n
d
 
s
p
e
c
t
a
t
o
r
s
,
 
a
t
 
m
o
s
t
 
i
t
s
t
h
i
r
t
y
 
r
o
w
s
 
l
e
s
s
 
i
t
s
 
A
I
.
 
I
t
s
 
h
o
s
t
 
s
e
t
s
 
i
t
 
a
t
 
C
r
e
a
t
e
 
G
a
m
e
 
a
n
d
 
c
h
a
n
g
e
s
 
i
t
 
i
n
 
t
h
e
 
r
o
o
m
 
w
i
t
h
t
h
e
 
t
e
a
m
 
b
a
r
'
s
 
R
o
o
m
 
s
i
z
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
 
h
o
s
t
'
s
 
g
a
m
e
 
a
d
v
e
r
t
i
s
e
s
 
a
g
a
i
n
 
t
o
 
t
h
e
 
l
o
b
b
y
;
 
a
 
l
o
w
e
r
s
i
z
e
 
s
e
n
d
s
 
n
o
 
o
n
e
 
a
w
a
y
,
 
i
t
 
o
n
l
y
 
k
e
e
p
s
 
n
e
w
c
o
m
e
r
s
 
o
u
t
.
 
T
h
e
 
h
o
s
t
 
m
a
y
 
w
a
t
c
h
 
t
o
o
,
 
w
i
t
h
 
t
h
e
S
p
e
c
t
a
t
o
r
s
'
 
W
a
t
c
h
 
o
r
 
b
y
 
d
r
a
g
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
 
r
o
w
 
t
h
e
r
e
,
 
a
n
d
 
p
l
a
y
s
 
a
g
a
i
n
 
w
i
t
h
 
a
 
t
e
a
m
'
s
 
J
o
i
n
,
a
s
 
a
 
g
u
e
s
t
 
w
o
u
l
d
;
 
s
o
m
e
o
n
e
 
e
l
s
e
,
 
o
r
 
t
w
o
 
o
r
 
m
o
r
e
 
A
I
,
 
m
u
s
t
 
p
l
a
y
 
f
o
r
 
t
h
e
 
m
a
t
c
h
 
t
o
 
s
t
a
r
t
.
N
o
t
h
i
n
g
 
n
e
w
 
t
r
a
v
e
l
s
.
 
A
n
 
o
l
d
e
r
 
h
o
s
t
 
k
e
e
p
s
 
i
t
s
 
C
r
e
a
t
e
 
G
a
m
e
 
M
a
x
 
p
l
a
y
e
r
s
 
a
n
d
 
a
l
w
a
y
s
 
p
l
a
y
s
,
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
d
o
e
s
 
a
g
a
i
n
.
E
v
e
r
y
o
n
e
 
i
n
 
a
 
V
E
R
A
 
r
o
o
m
 
m
a
y
 
w
a
t
c
h
 
w
h
i
l
e
 
t
w
o
 
o
r
 
m
o
r
e
 
A
I
 
p
l
a
y
,
 
a
 
m
a
t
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
 
r
o
o
m
 
n
e
v
e
r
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
u
n
s
 
u
n
t
i
l
 
o
n
e
 
A
I
,
 
o
r
 
o
n
e
 
t
e
a
m
 
o
f
 
t
h
e
m
,
 
i
s
 
l
e
f
t
:
 
n
o
 
s
p
e
c
t
a
t
o
r
'
s
 
d
e
f
e
a
t
d
e
c
i
d
e
s
 
i
t
,
 
a
n
d
 
t
h
e
 
A
I
 
l
e
f
t
 
d
o
 
n
o
t
 
b
a
n
d
 
t
o
g
e
t
h
e
r
 
w
h
e
n
 
o
n
e
 
f
a
l
l
s
 
(
`
[
A
I
]
 
P
a
r
a
n
o
i
d
`
)
.
 
I
t
s
s
p
e
c
t
a
t
o
r
s
 
l
o
o
k
 
o
n
 
f
r
o
m
 
o
n
e
 
s
t
a
r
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
 
f
i
r
s
t
 
A
I
 
t
h
e
n
 
t
a
k
e
s
,
 
s
o
 
t
h
e
 
m
a
p
 
n
e
e
d
s
 
a
s
t
a
r
t
 
f
o
r
 
e
a
c
h
 
A
I
.
 
T
h
e
 
l
o
b
b
y
 
p
l
a
c
e
s
 
i
t
s
 
r
e
l
a
y
 
b
y
 
t
h
e
 
p
e
o
p
l
e
 
w
a
t
c
h
i
n
g
 
a
n
d
 
l
i
s
t
s
 
i
t
 
t
o
w
a
t
c
h
 
l
i
k
e
 
a
n
y
 
m
a
t
c
h
 
(
[
W
a
t
c
h
i
n
g
]
(
#
w
a
t
c
h
i
n
g
)
)
,
 
a
l
s
o
 
w
h
e
n
 
o
n
e
 
p
e
r
s
o
n
 
a
l
o
n
e
 
w
a
t
c
h
e
s
,
 
t
o
g
a
m
e
s
 
t
h
a
t
 
c
a
n
 
w
a
t
c
h
 
i
t
 
(
`
V
e
r
a
-
W
a
t
c
h
-
A
I
:
 
1
`
)
.
 
N
o
t
h
i
n
g
 
n
e
w
 
t
r
a
v
e
l
s
.
 
A
 
l
o
b
b
y
 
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
 
t
h
i
s
 
r
e
f
u
s
e
s
 
t
o
 
s
t
a
r
t
 
i
t
,
 
a
n
d
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
s
a
y
s
 
t
h
e
 
m
a
t
c
h
 
c
o
u
l
d
 
n
o
t
 
s
t
a
r
t
;
 
a
n
o
l
d
e
r
 
g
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
 
r
u
l
e
 
t
h
a
t
 
s
o
m
e
o
n
e
 
p
l
a
y
s
,
 
a
n
d
 
a
 
r
o
l
l
b
a
c
k
 
d
o
e
s
 
a
g
a
i
n
.
A
 
V
E
R
A
 
r
o
o
m
 
w
h
o
s
e
 
h
o
s
t
 
l
e
a
v
e
s
 
s
t
a
y
s
 
o
p
e
n
 
w
h
e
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
 
l
e
f
t
 
i
n
 
i
t
 
s
a
i
d
 
a
t
 
s
i
g
n
-
i
n
 
t
h
a
t
i
t
 
c
a
n
 
t
a
k
e
 
o
v
e
r
 
(
`
V
e
r
a
-
H
o
s
t
-
H
a
n
d
o
v
e
r
:
 
1
`
,
 
s
e
n
t
 
b
y
 
e
v
e
r
y
 
g
a
m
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
 
t
h
i
s
)
:
 
t
h
e
l
o
b
b
y
 
m
a
k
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
 
w
h
o
 
h
a
s
 
b
e
e
n
 
i
n
 
i
t
 
l
o
n
g
e
s
t
 
i
t
s
 
h
o
s
t
 
a
n
d
 
s
e
n
d
s
 
`
h
o
s
t
_
c
h
a
n
g
e
d
`
b
e
f
o
r
e
 
t
h
e
 
o
l
d
 
h
o
s
t
'
s
 
`
m
e
m
b
e
r
_
l
e
f
t
`
 
(
d
o
c
s
/
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
 
"
H
o
s
t
 
h
a
n
d
o
v
e
r
"
)
.
 
T
h
e
 
n
e
w
h
o
s
t
'
s
 
g
a
m
e
 
o
p
e
n
s
 
t
h
e
 
r
o
o
m
 
a
g
a
i
n
 
f
r
o
m
 
i
t
s
 
o
w
n
 
r
o
o
m
 
s
e
t
t
i
n
g
s
,
 
a
s
 
C
r
e
a
t
e
 
G
a
m
e
 
d
o
e
s
,
 
a
n
d
s
e
a
t
s
 
e
v
e
r
y
o
n
e
 
s
t
i
l
l
 
t
h
e
r
e
,
 
r
a
i
s
i
n
g
 
i
t
s
 
R
o
o
m
 
s
i
z
e
 
a
n
d
 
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
 
S
p
e
c
t
a
t
o
r
s
 
w
h
e
r
e
 
i
t
s
o
w
n
 
s
e
t
t
i
n
g
s
 
w
o
u
l
d
 
l
e
a
v
e
 
s
o
m
e
o
n
e
 
o
u
t
;
 
t
h
e
 
o
t
h
e
r
s
'
 
g
a
m
e
s
 
e
n
t
e
r
 
i
t
 
a
g
a
i
n
 
a
s
 
a
f
t
e
r
 
a
 
j
o
i
n
.
A
 
r
o
o
m
 
n
a
m
e
d
 
a
s
 
g
a
m
e
s
 
n
a
m
e
 
r
o
o
m
s
 
(
`
<
n
a
m
e
>
'
s
_
g
a
m
e
`
)
 
t
a
k
e
s
 
t
h
e
 
n
e
w
 
h
o
s
t
'
s
 
n
a
m
e
 
u
n
l
e
s
s
a
n
o
t
h
e
r
 
o
p
e
n
 
r
o
o
m
 
h
a
s
 
i
t
;
 
t
h
e
 
r
o
o
m
 
i
s
 
l
i
s
t
e
d
 
t
o
 
t
h
e
 
n
e
w
 
h
o
s
t
'
s
 
v
e
r
s
i
o
n
 
a
n
d
 
s
t
a
y
s
 
r
a
n
k
e
d
o
r
 
u
n
r
a
n
k
e
d
 
a
s
 
i
t
 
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
.
 
T
h
e
 
c
h
a
t
 
s
t
a
y
s
,
 
a
n
d
 
i
t
 
s
a
y
s
 
w
h
o
 
l
e
f
t
 
a
n
d
 
w
h
o
 
h
o
s
t
s
 
n
o
w
.
 
A
r
o
o
m
 
t
h
a
t
 
c
o
m
e
s
 
b
a
c
k
 
a
f
t
e
r
 
i
t
s
 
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
 
i
t
s
 
h
o
s
t
 
g
o
e
s
 
t
o
 
i
t
s
 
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
 
t
h
r
o
u
g
h
 
`
r
o
o
m
_
r
e
o
p
e
n
e
d
`
.
 
I
n
 
a
 
r
o
o
m
 
w
i
t
h
 
a
n
 
o
l
d
e
r
 
g
a
m
e
 
i
n
 
i
t
,
 
o
r
 
a
 
Q
u
i
c
k
 
M
a
t
c
h
r
o
o
m
,
 
t
h
e
 
g
u
e
s
t
s
 
r
e
c
e
i
v
e
 
`
c
h
a
n
n
e
l
_
l
e
f
t
`
 
w
h
e
n
 
t
h
e
 
h
o
s
t
 
l
e
a
v
e
s
.
 
R
e
l
e
a
s
e
d
 
g
a
m
e
s
 
a
l
r
e
a
d
y
c
l
o
s
e
 
t
h
e
 
r
o
o
m
 
o
n
 
t
h
a
t
 
e
v
e
n
t
.
 
R
o
l
l
i
n
g
 
t
h
e
 
l
o
b
b
y
 
b
a
c
k
 
c
a
n
 
a
l
s
o
 
s
h
o
w
 
t
h
e
 
o
l
d
 
g
e
n
e
r
i
c
r
e
f
u
s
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
 
c
l
o
s
e
.
 
A
 
l
o
b
b
y
 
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
 
h
o
s
t
 
h
a
n
d
o
v
e
r
 
c
l
o
s
e
s
 
e
v
e
r
y
 
s
u
c
h
 
r
o
o
m
.
I
n
 
a
 
V
E
R
A
 
r
o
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
 
s
t
a
r
t
,
 
t
h
e
 
h
o
s
t
 
a
n
d
 
e
v
e
r
y
 
g
u
e
s
t
 
c
a
n
 
p
r
e
s
s
 
L
o
b
b
y
 
t
o
 
l
o
o
k
 
r
o
u
n
d
t
h
e
 
p
u
b
l
i
c
 
l
o
b
b
y
 
w
h
i
l
e
 
s
t
a
y
i
n
g
 
i
n
 
t
h
e
 
r
o
o
m
,
 
a
n
d
 
B
a
c
k
 
t
o
 
R
o
o
m
 
s
h
o
w
s
 
t
h
e
 
r
o
o
m
 
a
g
a
i
n
(
d
o
c
s
/
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
 
"
V
i
s
i
t
i
n
g
 
t
h
e
 
l
o
b
b
y
"
)
.
 
T
h
e
 
r
o
o
m
 
g
o
e
s
 
o
n
 
h
i
d
d
e
n
:
 
i
t
s
 
c
h
a
t
,
 
p
i
c
k
s
,
r
e
a
d
i
n
e
s
s
 
a
n
d
 
n
e
w
c
o
m
e
r
s
 
k
e
e
p
 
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
 
v
i
s
i
t
o
r
'
s
 
g
a
m
e
,
 
a
n
d
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
k
e
e
p
s
s
e
a
t
i
n
g
 
n
e
w
c
o
m
e
r
s
.
 
T
h
e
 
r
o
o
m
'
s
 
s
t
a
r
t
 
b
r
i
n
g
s
 
e
v
e
r
y
o
n
e
 
b
a
c
k
 
t
o
 
i
t
.
 
T
h
e
 
n
e
w
 
c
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
`
v
i
s
i
t
_
l
o
b
b
y
`
 
a
n
d
 
`
e
n
d
_
v
i
s
i
t
`
,
 
a
n
d
 
t
h
e
 
l
o
b
b
y
 
m
a
r
k
s
 
t
h
e
 
v
i
s
i
t
e
d
 
l
o
b
b
y
'
s
 
`
j
o
i
n
e
d
`
,
 
`
c
h
a
t
`
,
`
m
e
m
b
e
r
_
j
o
i
n
e
d
`
 
a
n
d
 
`
m
e
m
b
e
r
_
l
e
f
t
`
 
w
i
t
h
 
`
v
i
s
i
t
`
.
 
R
e
l
e
a
s
e
d
 
g
a
m
e
s
 
n
e
v
e
r
 
s
e
n
d
 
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
s
,
a
n
d
 
n
o
b
o
d
y
 
e
l
s
e
 
s
e
e
s
 
a
 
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
:
 
a
 
v
i
s
i
t
o
r
 
i
s
 
a
 
m
e
m
b
e
r
 
o
f
 
b
o
t
h
 
c
h
a
n
n
e
l
s
,
 
l
i
s
t
e
d
 
i
n
 
t
h
e
p
u
b
l
i
c
 
l
o
b
b
y
 
t
o
o
.
 
A
 
l
o
b
b
y
 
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
 
t
h
i
s
 
l
i
s
t
s
 
n
o
 
`
v
i
s
i
t
_
l
o
b
b
y
`
 
a
m
o
n
g
 
t
h
e
 
s
i
g
n
-
i
n
a
n
s
w
e
r
'
s
 
`
f
e
a
t
u
r
e
s
`
,
 
s
o
 
t
h
e
 
g
a
m
e
 
g
r
e
y
s
 
L
o
b
b
y
 
o
u
t
.
 
O
n
e
 
r
o
l
l
e
d
 
b
a
c
k
 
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
g
n
-
i
n
r
e
f
u
s
e
s
 
`
v
i
s
i
t
_
l
o
b
b
y
`
;
 
t
h
e
 
g
a
m
e
 
t
h
e
n
 
s
a
y
s
 
i
t
 
c
o
u
l
d
 
n
o
t
 
g
o
 
t
o
 
t
h
e
 
l
o
b
b
y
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
y
e
r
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
 
r
o
o
m
.
 
A
 
r
o
l
l
b
a
c
k
 
d
u
r
i
n
g
 
a
 
v
i
s
i
t
 
l
e
a
v
e
s
 
t
h
e
 
v
i
s
i
t
o
r
 
i
n
 
b
o
t
h
 
c
h
a
n
n
e
l
s
:
 
t
h
e
o
l
d
e
r
 
l
o
b
b
y
 
s
e
n
d
s
 
t
h
e
 
p
u
b
l
i
c
 
l
o
b
b
y
'
s
 
e
v
e
n
t
s
 
t
o
 
t
h
e
i
r
 
g
a
m
e
 
u
n
m
a
r
k
e
d
,
 
w
h
i
c
h
 
t
a
k
e
s
 
t
h
e
m
 
a
s
t
h
e
 
r
o
o
m
'
s
,
 
a
n
d
 
r
e
f
u
s
e
s
 
B
a
c
k
 
t
o
 
R
o
o
m
'
s
 
`
e
n
d
_
v
i
s
i
t
`
 
a
n
d
 
t
h
e
i
r
 
l
o
b
b
y
 
c
h
a
t
 
w
i
t
h
 
a
 
n
o
t
i
c
e
.
 
A
h
o
s
t
 
w
h
o
 
v
i
s
i
t
e
d
 
t
h
e
n
 
s
e
a
t
s
 
t
h
e
 
p
u
b
l
i
c
 
l
o
b
b
y
'
s
 
n
e
w
c
o
m
e
r
s
 
i
n
 
t
h
e
i
r
 
r
o
o
m
;
 
t
h
e
 
o
l
d
e
r
 
l
o
b
b
y
r
e
f
u
s
e
s
 
o
p
t
i
o
n
s
 
n
a
m
i
n
g
 
t
h
e
m
,
 
s
o
 
t
h
e
 
r
o
o
m
 
c
a
n
n
o
t
 
s
t
a
r
t
 
u
n
t
i
l
 
t
h
o
s
e
 
p
l
a
y
e
r
s
 
l
e
a
v
e
 
t
h
e
p
u
b
l
i
c
 
l
o
b
b
y
 
o
r
 
t
h
e
 
h
o
s
t
 
l
e
a
v
e
s
 
t
h
e
 
r
o
o
m
,
 
a
n
d
 
a
 
v
i
s
i
t
o
r
 
w
h
o
 
j
o
i
n
s
 
t
h
e
 
p
u
b
l
i
c
 
l
o
b
b
y
 
a
g
a
i
n
i
s
 
l
i
s
t
e
d
 
t
w
i
c
e
.
 
R
o
l
l
 
t
h
e
 
l
o
b
b
y
 
b
a
c
k
 
p
a
s
t
 
t
h
i
s
 
o
n
l
y
 
w
h
e
n
 
n
o
 
r
o
o
m
 
h
a
s
 
a
 
v
i
s
i
t
o
r
.
 
T
h
e
p
u
b
l
i
c
 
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
 
a
 
s
t
r
a
n
d
e
d
 
v
i
s
i
t
o
r
 
u
n
t
i
l
 
t
h
i
s
 
l
o
b
b
y
 
i
s
 
b
a
c
k
 
a
n
d
 
t
h
e
y
 
l
e
a
v
e
 
t
h
e
 
r
o
o
m
o
r
 
s
i
g
n
 
o
u
t
;
 
a
n
 
e
n
t
r
y
 
w
h
o
s
e
 
s
e
s
s
i
o
n
 
e
n
d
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
 
o
l
d
e
r
 
l
o
b
b
y
 
s
t
a
y
s
 
l
i
s
t
e
d
 
u
n
t
i
l
t
h
e
 
s
t
o
r
e
 
i
s
 
f
i
x
e
d
.
G
a
m
e
s
 
0
.
3
.
2
 
t
o
 
0
.
3
.
4
 
h
a
d
 
a
 
h
o
s
t
 
s
e
t
t
i
n
g
,
 
B
a
l
a
n
c
e
 
a
u
t
o
m
a
t
i
c
a
l
l
y
,
 
t
h
a
t
 
t
r
a
v
e
l
s
 
o
n
l
i
n
e
 
a
s
`
l
a
u
n
c
h
.
o
p
t
i
o
n
s
.
a
u
t
o
_
b
a
l
a
n
c
e
`
 
a
n
d
 
h
a
d
 
t
h
e
 
l
o
b
b
y
 
b
a
l
a
n
c
e
 
t
h
e
 
r
o
o
m
 
5
 
s
e
c
o
n
d
s
 
a
f
t
e
r
 
w
h
o
p
l
a
y
s
 
o
r
 
t
h
e
 
T
e
a
m
s
 
c
o
u
n
t
 
c
h
a
n
g
e
d
.
 
C
u
r
r
e
n
t
 
g
a
m
e
s
 
n
e
i
t
h
e
r
 
o
f
f
e
r
 
i
t
 
n
o
r
 
s
e
n
d
 
i
t
.
 
A
 
c
u
r
r
e
n
t
g
u
e
s
t
 
r
e
a
d
s
 
a
n
d
 
i
g
n
o
r
e
s
 
i
t
 
i
n
 
s
u
c
h
 
a
 
h
o
s
t
'
s
 
r
o
o
m
,
 
w
h
i
c
h
 
c
a
n
n
o
t
 
s
t
a
r
t
 
a
n
y
w
a
y
,
 
s
i
n
c
e
 
t
h
e
v
e
r
s
i
o
n
s
 
d
i
f
f
e
r
:
 
t
h
e
 
g
u
e
s
t
'
s
 
T
e
a
m
 
l
i
s
t
 
a
n
d
 
t
e
a
m
 
h
e
a
d
e
r
s
'
 
J
o
i
n
 
s
t
a
y
 
o
p
e
n
,
 
t
h
a
t
 
h
o
s
t
'
s
g
a
m
e
 
k
e
e
p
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
'
s
 
t
e
a
m
,
 
a
n
d
 
t
h
e
 
g
u
e
s
t
 
i
s
 
t
o
l
d
 
t
h
e
 
h
o
s
t
 
d
i
d
 
n
o
t
 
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
 
t
h
e
c
h
o
i
c
e
.
 
T
h
a
t
 
h
o
s
t
'
s
 
o
w
n
 
b
a
l
a
n
c
e
 
s
t
i
l
l
 
m
o
v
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
s
.
 
A
 
r
e
l
e
a
s
e
d
 
g
u
e
s
t
 
i
n
 
a
 
c
u
r
r
e
n
t
h
o
s
t
'
s
 
r
o
o
m
 
s
e
e
s
 
t
h
e
 
s
e
t
t
i
n
g
 
o
f
f
;
 
t
h
e
 
h
o
s
t
'
s
 
B
a
l
a
n
c
e
 
t
e
a
m
s
,
 
i
n
 
Q
u
i
c
k
 
T
e
a
m
 
S
e
t
u
p
,
 
s
t
i
l
l
 
e
v
e
n
s
 
t
h
e
 
t
e
a
m
s
.
A
 
V
E
R
A
 
r
o
o
m
 
q
u
e
u
e
s
 
i
t
s
 
s
p
e
c
t
a
t
o
r
s
 
f
o
r
 
s
e
a
t
s
.
 
A
 
s
p
e
c
t
a
t
o
r
 
w
h
o
 
a
s
k
s
 
t
o
 
p
l
a
y
 
w
h
i
l
e
 
n
o
 
s
e
a
t
i
s
 
f
r
e
e
,
 
w
i
t
h
 
a
 
t
e
a
m
 
h
e
a
d
e
r
'
s
 
J
o
i
n
 
Q
u
e
u
e
 
o
r
,
 
i
n
 
a
 
r
o
o
m
 
w
i
t
h
o
u
t
 
t
e
a
m
s
,
 
a
s
 
a
 
n
e
w
c
o
m
e
r
 
w
h
o
p
r
e
f
e
r
s
 
t
o
 
p
l
a
y
,
 
j
o
i
n
s
 
t
h
e
 
e
n
d
 
o
f
 
t
h
e
 
h
o
s
t
'
s
 
j
o
i
n
 
q
u
e
u
e
;
 
L
e
a
v
e
 
Q
u
e
u
e
,
 
o
r
 
p
i
c
k
i
n
g
 
t
o
 
w
a
t
c
h
 
a
g
a
i
n
,
 
l
e
a
v
e
s
 
i
t
.
 
T
h
e
 
h
o
s
t
'
s
g
a
m
e
 
o
w
n
s
 
t
h
e
 
q
u
e
u
e
 
a
s
 
i
t
 
o
w
n
s
 
s
e
a
t
i
n
g
:
 
w
h
e
n
 
a
 
s
e
a
t
 
f
r
e
e
s
 
(
a
 
p
l
a
y
e
r
 
l
e
a
v
e
s
 
o
r
 
s
t
a
r
t
s
w
a
t
c
h
i
n
g
,
 
o
r
 
t
h
e
 
h
o
s
t
 
a
d
d
s
 
a
 
s
l
o
t
 
o
r
 
r
e
m
o
v
e
s
 
a
n
 
A
I
)
,
 
i
t
 
s
e
a
t
s
 
t
h
e
 
f
i
r
s
t
 
s
p
e
c
t
a
t
o
r
 
i
n
 
t
h
e
q
u
e
u
e
 
a
s
 
i
t
s
 
o
w
n
 
S
e
a
t
 
w
o
u
l
d
 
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
 
i
t
s
 
o
p
t
i
o
n
s
.
 
T
h
e
 
q
u
e
u
e
'
s
 
o
r
d
e
r
 
t
r
a
v
e
l
s
 
o
n
l
i
n
e
a
s
 
`
l
a
u
n
c
h
.
o
p
t
i
o
n
s
.
q
u
e
u
e
`
 
a
n
d
 
o
n
 
L
A
N
 
a
s
 
`
b
o
d
y
.
r
o
o
m
.
o
p
t
i
o
n
s
.
q
u
e
u
e
`
.
 
E
v
e
r
y
 
g
a
m
e
 
i
n
t
h
e
 
r
o
o
m
 
l
i
s
t
s
 
t
h
e
 
w
a
i
t
i
n
g
 
s
p
e
c
t
a
t
o
r
s
 
f
i
r
s
t
,
 
e
a
c
h
 
w
i
t
h
 
i
t
s
 
p
l
a
c
e
 
b
e
f
o
r
e
 
i
t
s
 
n
a
m
e
,
 
a
n
d
 
a
w
a
i
t
i
n
g
 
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
 
g
a
m
e
 
s
a
y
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
 
w
h
e
n
 
a
 
s
e
a
t
 
c
a
m
e
 
f
r
e
e
.
 
A
s
 
w
i
t
h
 
T
e
a
m
s
,
 
a
n
o
l
d
e
r
 
g
u
e
s
t
 
i
s
 
r
e
f
u
s
e
d
 
a
t
 
L
A
N
'
s
 
b
u
i
l
d
 
c
h
e
c
k
 
a
n
d
 
o
n
l
i
n
e
 
c
a
n
n
o
t
 
r
e
a
d
 
t
h
e
 
o
p
t
i
o
n
s
 
w
h
i
l
e
a
n
y
o
n
e
 
w
a
i
t
s
.
 
A
 
l
o
b
b
y
 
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
 
t
h
e
 
q
u
e
u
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
 
f
i
e
l
d
;
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
s
t
o
p
s
q
u
e
u
e
i
n
g
 
i
n
 
t
h
a
t
 
r
o
o
m
,
 
s
a
y
s
 
s
o
 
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
s
 
o
p
t
i
o
n
s
 
a
g
a
i
n
,
 
a
n
d
 
i
t
s
 
s
p
e
c
t
a
t
o
r
s
 
k
e
e
p
w
a
t
c
h
i
n
g
.
 
A
 
r
o
l
l
b
a
c
k
 
p
a
s
t
 
T
e
a
m
s
 
t
h
e
n
 
t
u
r
n
s
 
T
e
a
m
s
 
O
f
f
 
t
o
o
.
N
e
t
w
o
r
k
 
r
o
o
m
s
 
s
e
a
t
 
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
 
o
n
 
a
n
 
a
u
t
h
o
r
e
d
 
m
a
p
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
 
m
a
p
s
 
t
h
a
t
 
s
e
a
t
 
u
p
 
t
o
1
2
0
 
i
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
.
 
F
o
r
 
m
a
p
s
 
w
i
t
h
 
m
o
r
e
 
t
h
a
n
 
3
0
 
s
t
a
r
t
s
,
 
t
h
e
 
h
o
s
t
 
a
d
v
e
r
t
i
s
e
s
 
3
0
 
a
n
d
g
u
e
s
t
s
 
v
e
r
i
f
y
 
t
h
e
 
s
a
m
e
 
c
a
p
a
c
i
t
y
.
 
C
r
e
a
t
e
 
R
a
n
d
o
m
 
M
a
p
 
a
n
d
 
i
m
p
o
r
t
e
d
 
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
 
s
e
e
d
s
 
s
u
p
p
o
r
t
 
u
p
 
t
o
 
3
0
s
t
a
r
t
s
 
i
n
 
a
 
r
o
o
m
.
 
T
h
e
 
r
o
o
m
 
o
f
f
e
r
s
 
t
h
e
 
s
i
z
e
s
 
p
a
s
t
 
V
e
r
y
 
L
a
r
g
e
,
 
t
h
e
 
a
d
d
e
d
 
l
a
n
d
f
o
r
m
 
a
n
d
t
h
e
a
t
e
r
s
,
 
A
d
v
a
n
c
e
d
,
 
F
a
i
r
 
S
t
a
r
t
s
,
 
E
x
t
r
a
s
,
 
P
r
e
s
e
t
s
 
a
n
d
 
E
x
p
o
r
t
 
M
a
p
.
 
A
 
m
a
p
 
f
o
r
 
m
o
r
e
 
t
h
a
n
 
e
i
g
h
t
 
p
l
a
y
e
r
s
 
s
t
a
g
e
s
 
o
n
e
 
`
W
`
 
s
l
o
t
 
f
o
r
 
e
a
c
h
 
s
t
a
r
t
(
`
S
c
e
n
a
r
i
o
S
t
a
r
t
S
t
a
g
i
n
g
:
:
t
o
_
w
_
t
e
x
t
`
)
,
 
s
o
 
i
t
s
 
r
e
c
o
r
d
 
r
u
n
s
 
p
a
s
t
 
t
h
e
 
n
a
t
i
v
e
 
3
7
 
n
u
m
b
e
r
s
 
a
n
d
5
1
2
 
b
y
t
e
s
,
 
u
p
 
t
o
 
2
0
4
8
 
(
`
m
a
p
s
:
:
c
h
e
c
k
e
d
_
s
t
a
g
i
n
g
`
)
;
 
i
t
 
t
r
a
v
e
l
s
 
a
s
 
a
n
y
 
r
a
n
d
o
m
 
m
a
p
'
s
 
d
o
e
s
,
 
o
n
L
A
N
 
i
n
 
t
h
e
 
h
o
s
t
'
s
 
o
p
t
i
o
n
s
 
a
n
d
 
o
n
l
i
n
e
 
a
s
 
`
r
a
n
d
o
m
_
m
a
p
`
 
(
[
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
)
)
.
T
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
 
r
u
l
e
s
 
d
i
g
e
s
t
 
c
o
v
e
r
s
 
V
E
R
A
'
s
 
t
o
w
n
 
c
a
t
a
l
o
g
u
e
 
a
n
d
 
`
[
E
x
t
r
a
s
]
`
,
 
w
h
i
c
h
 
e
a
c
h
 
g
a
m
e
r
e
s
o
l
v
e
s
 
f
r
o
m
 
i
t
s
 
o
w
n
 
f
i
l
e
s
,
 
s
o
 
p
l
a
y
e
r
s
 
w
h
o
s
e
 
g
a
m
e
s
 
w
o
u
l
d
 
b
u
i
l
d
 
d
i
f
f
e
r
e
n
t
 
t
o
w
n
s
 
a
r
e
r
e
f
u
s
e
d
 
a
t
 
S
t
a
r
t
 
a
s
 
o
n
 
a
n
y
 
r
u
l
e
s
 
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
.
 
I
n
 
a
 
g
a
m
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
A
r
e
s
.
d
l
l
l
o
a
d
e
d
:
 
t
h
e
 
m
o
d
 
s
h
i
p
s
 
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
,
 
o
r
 
t
h
e
 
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
 
i
s
 
O
n
)
 
t
h
e
 
s
e
e
d
'
s
 
e
f
f
e
c
t
i
v
e
 
d
i
g
e
s
t
a
l
s
o
 
c
o
v
e
r
s
 
i
t
s
 
`
U
r
b
a
n
A
r
e
a
s
=
`
 
k
e
y
 
a
n
d
 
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
 
r
u
l
e
s
 
d
i
g
e
s
t
 
A
r
e
s
'
 
`
[
U
r
b
a
n
]
`
 
l
i
s
t
s
;
t
h
e
 
r
u
l
e
s
 
a
g
r
e
e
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
 
c
o
v
e
r
s
 
w
h
i
c
h
 
w
a
y
 
e
a
c
h
 
g
a
m
e
r
e
a
d
s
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
 
n
e
w
 
i
s
 
e
x
c
h
a
n
g
e
d
.
 
A
 
g
u
e
s
t
 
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
 
o
t
h
e
r
 
w
a
y
 
a
c
c
e
p
t
s
 
t
h
e
 
h
o
s
t
'
s
s
e
e
d
 
b
y
t
e
s
 
a
n
d
 
i
s
 
r
e
f
u
s
e
d
 
b
y
 
t
h
a
t
 
a
g
r
e
e
m
e
n
t
,
 
w
h
o
s
e
 
t
e
x
t
 
n
a
m
e
s
 
t
h
e
 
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
.
 
A
p
r
e
v
i
e
w
 
l
a
r
g
e
r
 
t
h
a
n
 
t
h
e
 
5
1
2
 
K
i
B
 
p
r
e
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
e
r
,
 
a
s
 
E
n
o
r
m
o
u
s
 
a
n
d
 
C
o
l
o
s
s
a
l
 
m
a
p
s
 
m
a
k
e
,
 
i
s
 
w
r
i
t
t
e
n
 
a
t
 
h
a
l
f
 
s
i
z
e
 
u
n
t
i
l
 
i
t
 
f
i
t
s
.
A
 
L
A
N
 
g
u
e
s
t
 
o
f
 
a
n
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
 
i
s
 
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
.
 
O
n
l
i
n
e
,
 
a
n
 
o
l
d
e
r
 
g
u
e
s
t
c
a
n
n
o
t
 
r
e
a
d
 
o
p
t
i
o
n
s
 
c
a
r
r
y
i
n
g
 
s
u
c
h
 
a
 
m
a
p
 
a
n
d
 
s
a
y
s
 
t
h
e
 
u
p
d
a
t
e
 
w
a
s
 
i
n
v
a
l
i
d
,
 
i
n
 
a
 
r
o
o
m
 
t
h
a
t
c
a
n
n
o
t
 
s
t
a
r
t
,
 
s
i
n
c
e
 
i
t
s
 
p
l
a
y
e
r
s
'
 
v
e
r
s
i
o
n
s
 
d
i
f
f
e
r
.
 
A
 
l
o
b
b
y
 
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
 
t
h
e
s
e
 
m
a
p
s
 
r
e
f
u
s
e
s
o
p
t
i
o
n
s
 
c
a
r
r
y
i
n
g
 
o
n
e
 
w
i
t
h
 
4
0
0
 
`
i
n
v
a
l
i
d
_
o
p
t
i
o
n
s
`
;
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
s
a
y
s
 
s
o
 
a
n
d
 
k
e
e
p
s
 
i
t
s
o
t
h
e
r
 
o
p
t
i
o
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
 
h
o
s
t
 
p
i
c
k
s
 
a
 
s
m
a
l
l
e
r
 
m
a
p
.
 
A
 
r
o
l
l
b
a
c
k
 
o
f
 
t
h
e
 
g
a
m
e
r
e
t
u
r
n
s
 
r
o
o
m
s
 
t
o
 
t
h
e
 
e
i
g
h
t
-
p
l
a
y
e
r
 
d
i
a
l
o
g
;
 
o
n
e
 
o
f
 
t
h
e
 
l
o
b
b
y
 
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
s
e
 
m
a
p
s
 
a
g
a
i
n
.
T
h
e
 
h
o
s
t
 
o
f
 
a
 
V
E
R
A
 
r
o
o
m
 
c
a
n
 
a
l
s
o
 
s
e
t
 
a
 
s
e
a
t
e
d
 
g
u
e
s
t
'
s
 
s
i
d
e
,
 
c
o
l
o
u
r
,
 
s
t
a
r
t
 
a
n
d
 
t
e
a
m
 
f
r
o
m
t
h
e
 
g
u
e
s
t
'
s
 
r
o
w
.
 
T
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
c
h
e
c
k
s
 
t
h
e
 
c
h
a
n
g
e
 
a
s
 
i
t
 
c
h
e
c
k
s
 
t
h
e
 
g
u
e
s
t
'
s
 
o
w
n
 
p
i
c
k
 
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
 
i
n
 
i
t
s
 
o
p
t
i
o
n
s
,
 
a
s
 
`
/
b
a
l
a
n
c
e
`
'
s
 
m
o
v
e
s
 
t
r
a
v
e
l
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
 
n
e
w
 
g
o
e
s
 
o
v
e
r
 
t
h
e
 
w
i
r
e
:
a
 
r
e
l
e
a
s
e
d
 
g
u
e
s
t
 
s
h
o
w
s
 
i
t
 
a
s
 
i
t
 
s
h
o
w
s
 
a
n
y
 
r
o
w
 
t
h
e
 
h
o
s
t
 
s
e
n
d
s
,
 
a
n
d
 
a
n
 
o
l
d
e
r
 
h
o
s
t
 
j
u
s
t
d
o
e
s
n
'
t
 
o
f
f
e
r
 
i
t
.
 
A
 
g
u
e
s
t
'
s
 
o
w
n
 
p
i
c
k
 
s
e
n
t
 
a
t
 
t
h
e
 
s
a
m
e
 
m
o
m
e
n
t
 
c
a
r
r
i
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
 
r
o
w
 
a
n
d
w
i
n
s
 
o
n
 
t
h
e
 
h
o
s
t
.
 
O
n
l
i
n
e
,
 
a
 
g
a
m
e
 
s
e
n
d
s
 
i
t
s
 
r
o
o
m
 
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
 
t
h
e
 
l
o
b
b
y
 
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
;
 
a
n
e
w
e
r
 
o
p
t
i
o
n
s
,
 
m
a
p
-
s
t
a
t
u
s
 
o
r
 
r
e
a
d
y
 
c
o
m
m
a
n
d
 
r
e
p
l
a
c
e
s
 
a
n
 
o
l
d
e
r
 
o
n
e
 
o
f
 
t
h
e
 
s
a
m
e
 
k
i
n
d
 
t
h
a
t
i
s
 
s
t
i
l
l
 
w
a
i
t
i
n
g
,
 
a
n
d
 
g
o
e
s
 
o
u
t
 
a
f
t
e
r
 
w
h
a
t
e
v
e
r
 
w
a
s
 
q
u
e
u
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
#
#
#
 
B
u
i
l
d
 
c
h
e
c
k
T
w
o
 
g
a
m
e
s
 
p
l
a
y
 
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
l
y
 
o
n
 
o
n
e
 
b
u
i
l
d
:
 
t
h
e
i
r
 
`
s
h
e
l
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
s
e
t
u
p
:
:
a
g
r
e
e
m
e
n
t
:
:
v
e
r
s
i
o
n
(
)
`
,
t
h
e
 
p
a
c
k
a
g
e
 
v
e
r
s
i
o
n
 
a
n
d
 
`
V
E
R
A
2
0
K
_
N
E
T
W
O
R
K
_
B
U
I
L
D
`
 
j
o
i
n
e
d
 
b
y
 
`
:
`
,
 
m
u
s
t
 
b
e
 
e
q
u
a
l
.
 
b
u
i
l
d
.
r
s
 
h
a
s
h
e
s
i
n
t
o
 
`
V
E
R
A
2
0
K
_
N
E
T
W
O
R
K
_
B
U
I
L
D
`
 
t
h
e
 
f
i
l
e
s
 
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
 
a
n
d
 
`
s
e
r
v
i
c
e
s
/
r
e
l
a
y
-
p
r
o
t
o
c
o
l
/
s
r
c
`
,
 
t
h
e
m
a
n
i
f
e
s
t
s
,
 
`
C
a
r
g
o
.
l
o
c
k
`
 
a
n
d
 
`
b
u
i
l
d
.
r
s
`
,
 
b
y
 
p
a
t
h
 
a
n
d
 
c
o
n
t
e
n
t
 
w
i
t
h
 
C
R
L
F
 
l
i
n
e
 
e
n
d
i
n
g
s
 
c
o
u
n
t
e
d
 
a
s
L
F
,
 
a
n
d
 
e
v
e
r
y
 
e
n
a
b
l
e
d
 
C
a
r
g
o
 
f
e
a
t
u
r
e
 
b
u
t
 
t
h
e
 
t
e
s
t
 
g
r
o
u
p
s
 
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
 
t
h
r
e
a
d
 
p
o
o
l
(
`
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
`
)
,
 
w
h
i
c
h
 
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
 
h
o
w
 
t
h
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
b
u
i
l
d
:
:
a
d
d
_
f
e
a
t
u
r
e
s
`
)
.
 
O
n
e
c
o
m
m
i
t
 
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
 
s
a
m
e
 
f
e
a
t
u
r
e
s
 
t
h
e
r
e
f
o
r
e
 
m
a
t
c
h
e
s
 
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
,
 
a
n
d
 
a
n
y
 
o
t
h
e
r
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
 
k
e
e
p
s
 
g
a
m
e
s
 
a
p
a
r
t
:
 
a
 
d
e
f
a
u
l
t
 
b
u
i
l
d
 
(
`
d
e
v
-
o
v
e
r
l
a
y
s
`
)
 
n
e
v
e
r
 
m
e
e
t
s
 
a
`
-
-
n
o
-
d
e
f
a
u
l
t
-
f
e
a
t
u
r
e
s
`
 
r
e
l
e
a
s
e
,
 
A
P
K
 
o
r
 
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
 
a
n
d
 
a
 
`
-
-
l
a
n
`
 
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
 
d
o
e
s
n
o
t
 
m
e
e
t
 
a
 
`
-
-
n
e
t
w
o
r
k
`
 
o
n
e
.
 
A
 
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
 
b
u
i
l
t
 
w
i
t
h
 
`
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
 
s
a
m
e
 
p
a
c
k
a
g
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
o
u
t
 
i
t
,
 
a
n
d
 
t
h
e
 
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
 
w
i
t
h
 
t
h
e
 
p
a
c
k
a
g
e
'
s
 
o
t
h
e
r
 
f
e
a
t
u
r
e
s
(
`
-
-
n
o
-
d
e
f
a
u
l
t
-
f
e
a
t
u
r
e
s
 
-
-
f
e
a
t
u
r
e
s
 
w
a
s
m
-
n
e
t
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
 
h
o
w
 
a
 
l
a
u
n
c
h
e
r
 
s
e
a
t
s
 
d
e
s
k
t
o
p
 
a
n
d
b
r
o
w
s
e
r
 
p
l
a
y
e
r
s
 
i
n
 
o
n
e
 
r
o
o
m
.
 
A
f
t
e
r
 
a
 
r
o
l
l
b
a
c
k
 
t
o
 
a
 
b
u
i
l
d
 
t
h
a
t
 
c
o
u
n
t
s
 
`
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
`
 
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
s
 
t
h
e
 
b
u
i
l
d
 
a
t
 
a
 
s
t
a
r
t
,
 
s
u
c
h
 
a
 
r
o
o
m
 
i
s
 
r
e
f
u
s
e
d
 
a
t
 
i
t
s
 
s
t
a
r
t
.
 
E
a
r
l
i
e
r
 
b
u
i
l
d
s
 
a
d
d
 
`
:
0
`
 
a
n
d
 
t
h
e
i
r
 
P
h
o
b
o
s
,
 
N
P
a
t
c
h
 
a
n
d
 
N
P
B
U
G
 
f
l
a
g
s
 
(
`
:
0
0
0
0
`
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
)
,
 
w
h
i
c
h
 
t
h
e
 
h
a
s
h
 
a
l
r
e
a
d
y
 
c
o
v
e
r
s
;
 
t
h
e
y
 
a
r
e
 
r
e
f
u
s
e
d
 
a
s
 
a
n
y
 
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
 
i
s
.
-
 
L
A
N
:
 
t
h
e
 
h
o
s
t
 
d
e
n
i
e
s
 
a
 
j
o
i
n
 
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
 
b
u
i
l
d
 
(
r
e
a
s
o
n
 
8
)
,
 
a
n
d
 
t
h
e
 
g
u
e
s
t
 
s
e
e
s
 
R
e
q
u
e
s
t
 
 
d
e
n
i
e
d
 
a
n
d
 
"
V
E
R
A
2
0
k
 
b
u
i
l
d
 
o
r
 
e
n
a
b
l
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
e
a
t
u
r
e
s
 
d
i
f
f
e
r
.
"
 
(
`
V
E
R
A
:
L
a
n
B
u
i
l
d
D
i
f
f
e
r
s
`
)
.
 
 
T
h
e
 
g
u
e
s
t
 
c
h
e
c
k
s
 
t
h
e
 
h
o
s
t
'
s
 
b
u
i
l
d
 
i
n
 
t
h
e
 
j
o
i
n
'
s
 
a
n
s
w
e
r
 
a
s
 
w
e
l
l
,
 
s
o
 
n
o
 
r
o
o
m
 
h
o
l
d
s
 
t
w
o
 
 
b
u
i
l
d
s
.
-
 
O
n
l
i
n
e
:
 
t
h
e
 
s
i
g
n
-
i
n
 
n
a
m
e
s
 
t
h
e
 
v
e
r
s
i
o
n
 
(
`
V
e
r
a
-
B
u
i
l
d
`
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
 
`
r
e
a
d
y
`
 
a
n
d
 
`
m
a
p
_
s
t
a
t
u
s
`
 
 
c
a
r
r
i
e
s
 
i
t
.
 
T
h
e
 
l
o
b
b
y
 
h
i
d
e
s
 
r
o
o
m
s
 
a
n
d
 
m
a
t
c
h
e
s
 
o
f
 
a
n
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
,
 
o
r
 
o
f
 
a
n
o
t
h
e
r
 
v
e
r
s
i
o
n
 
 
w
h
e
r
e
 
a
 
g
a
m
e
 
n
a
m
e
s
 
n
o
 
b
u
i
l
d
,
 
a
n
d
 
s
t
a
r
t
s
 
a
 
m
a
t
c
h
 
o
n
l
y
 
w
h
e
n
 
e
v
e
r
y
 
p
l
a
y
e
r
'
s
 
i
s
 
e
q
u
a
l
 
 
(
[
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
#
s
i
g
n
-
i
n
-
h
e
a
d
e
r
s
)
)
;
 
a
 
w
a
t
c
h
e
r
'
s
 
g
a
m
e
 
c
o
m
p
a
r
e
s
 
i
t
s
 
o
w
n
 
 
w
i
t
h
 
t
h
e
 
m
a
t
c
h
'
s
 
b
e
f
o
r
e
 
i
t
 
l
o
a
d
s
.
 
A
 
g
a
m
e
 
o
f
 
t
h
e
 
n
e
w
e
s
t
 
r
e
l
e
a
s
e
'
s
 
v
e
r
s
i
o
n
 
o
n
 
a
n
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
 
i
s
 
t
o
l
d
 
i
t
 
i
s
 
n
o
t
 
t
h
e
 
r
e
l
e
a
s
e
 
(
[
c
u
r
r
e
n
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
 
p
a
t
h
]
(
#
c
u
r
r
e
n
t
-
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
-
p
a
t
h
)
)
.
-
 
S
t
a
r
t
:
 
e
v
e
r
y
 
n
e
t
w
o
r
k
 
s
t
a
r
t
 
f
o
l
d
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
 
s
t
a
r
t
 
i
d
e
n
t
i
t
y
 
t
h
e
 
r
e
l
a
y
 
a
n
d
 
L
A
N
'
s
 
s
t
a
r
t
u
p
 
 
c
o
m
p
a
r
e
 
(
`
S
t
a
r
t
u
p
A
g
r
e
e
m
e
n
t
`
)
,
 
s
o
 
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
 
m
a
t
c
h
 
o
f
 
t
w
o
 
b
u
i
l
d
s
,
 
w
h
i
c
h
 
n
o
 
l
o
b
b
y
 
 
c
o
m
p
a
r
e
s
,
 
i
s
 
r
e
f
u
s
e
d
 
a
t
 
i
t
s
 
s
t
a
r
t
.
 
T
h
a
t
 
i
d
e
n
t
i
t
y
 
a
l
s
o
 
n
a
m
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
 
 
w
h
a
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
 
r
e
a
d
s
 
f
r
o
m
 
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
o
d
e
l
 
f
i
l
e
s
 
(
[
a
b
o
v
e
]
(
#
c
u
r
r
e
n
t
-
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
-
p
a
t
h
)
)
.
-
 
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
:
 
`
[
S
e
t
t
i
n
g
s
]
 
E
x
p
e
c
t
e
d
V
e
r
s
i
o
n
`
 
i
s
 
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
 
i
t
,
 
a
s
 
`
-
-
p
r
o
b
e
`
 
 
r
e
p
o
r
t
s
 
i
t
 
(
[
e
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
#
p
r
o
b
e
)
)
.
#
#
#
 
R
o
o
m
 
r
u
l
e
s
T
h
e
 
L
A
N
 
e
n
v
e
l
o
p
e
 
c
a
r
r
i
e
s
 
t
w
o
 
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
p
e
e
d
 
v
a
l
u
e
s
.
 
`
c
u
r
r
e
n
t
_
s
p
e
e
d
`
 
a
p
p
l
i
e
s
 
t
o
t
h
e
 
g
u
e
s
t
'
s
 
l
i
v
e
 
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
 
(
`
0
x
0
0
5
E
4
D
E
1
`
)
.
 
`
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
 
s
e
t
u
p
 
t
r
a
c
k
b
a
r
(
`
0
x
0
0
5
E
4
E
0
1
`
)
 
a
n
d
 
t
h
e
 
s
p
e
e
d
 
c
o
p
i
e
d
 
i
n
t
o
 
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
 
l
a
u
n
c
h
 
(
`
0
x
0
0
5
E
7
4
A
A
`
)
.
 
T
h
e
s
t
o
c
k
 
b
o
d
y
 
o
m
i
t
s
 
t
h
e
 
s
p
e
e
d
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
 
v
a
l
u
e
 
a
c
q
u
i
r
e
s
 
a
 
s
e
c
o
n
d
 
w
i
r
e
 
o
w
n
e
r
.
A
 
n
e
t
w
o
r
k
 
r
o
o
m
 
p
l
a
y
s
 
i
t
s
 
h
o
s
t
'
s
 
r
u
l
e
s
 
(
`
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
H
o
s
t
R
u
l
e
s
`
)
:
 
t
h
e
 
h
o
s
t
'
s
T
e
r
r
a
i
n
 
D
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
 
b
o
x
,
 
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
 
a
n
d
[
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
 
Q
u
e
u
e
]
(
p
h
o
b
o
s
-
b
u
i
l
d
i
n
g
-
q
u
e
u
e
.
m
d
)
.
 
T
h
e
y
 
o
p
e
n
 
a
s
 
t
h
e
h
o
s
t
'
s
 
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
 
p
a
g
e
 
h
a
v
e
 
t
h
e
m
,
 
a
n
d
 
t
h
e
 
h
o
s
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
 
t
h
e
m
 
i
n
t
h
e
 
r
o
o
m
'
s
 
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
.
 
T
h
e
y
 
t
r
a
v
e
l
 
w
i
t
h
 
t
h
e
 
h
o
s
t
'
s
 
o
p
t
i
o
n
s
,
 
o
n
l
i
n
e
 
a
s
`
l
a
u
n
c
h
.
o
p
t
i
o
n
s
.
h
o
s
t
_
r
u
l
e
s
`
 
(
[
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
)
)
 
a
n
d
 
o
n
 
L
A
N
 
a
s
`
b
o
d
y
.
r
o
o
m
.
o
p
t
i
o
n
s
.
h
o
s
t
_
r
u
l
e
s
`
.
 
E
v
e
r
y
 
p
l
a
y
e
r
'
s
 
g
a
m
e
,
 
t
h
e
 
h
o
s
t
'
s
 
t
o
o
,
 
p
l
a
y
s
t
h
e
m
 
i
n
 
p
l
a
c
e
 
o
f
 
i
t
s
 
o
w
n
 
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
c
e
n
a
r
i
o
 
(
`
P
r
o
c
e
s
s
A
s
s
e
t
s
:
:
u
s
e
_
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
`
)
.
T
h
e
 
s
w
i
t
c
h
e
s
 
c
o
m
p
o
s
e
 
o
v
e
r
 
t
h
e
 
r
o
o
t
 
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
 
r
e
a
d
s
,
 
n
e
v
e
r
 
o
v
e
r
 
t
h
e
c
o
l
d
 
s
t
a
r
t
 
o
r
 
t
h
e
 
s
h
e
l
l
'
s
 
C
o
u
n
t
r
y
 
r
e
a
d
s
,
 
s
o
 
e
v
e
r
y
 
p
l
a
y
e
r
'
s
 
o
n
e
 
r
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
 
i
s
 
t
h
e
s
a
m
e
 
w
h
i
c
h
e
v
e
r
 
r
u
l
e
s
 
a
 
r
o
o
m
 
p
l
a
y
s
.
 
O
f
f
l
i
n
e
 
g
a
m
e
s
 
p
l
a
y
 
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
 
o
w
n
,
 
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
p
l
a
y
 
t
h
e
 
r
o
o
m
'
s
 
i
t
 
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
 
Q
u
i
c
k
 
M
a
t
c
h
 
r
o
o
m
 
h
a
s
 
n
o
n
e
:
 
t
h
e
 
g
u
e
s
t
'
s
 
g
a
m
e
 
d
r
o
p
s
a
n
y
 
i
t
s
 
h
o
s
t
 
s
e
n
d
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
b
b
y
 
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
m
 
t
h
e
r
e
.
 
A
[
c
a
m
p
a
i
g
n
 
r
o
o
m
]
(
#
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
-
c
a
m
p
a
i
g
n
-
r
o
o
m
s
)
 
p
l
a
y
s
 
n
o
n
e
 
e
i
t
h
e
r
,
 
w
h
a
t
e
v
e
r
 
i
t
s
 
h
o
s
t
'
s
a
r
e
 
(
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
`
)
.
 
A
 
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
 
n
e
t
w
o
r
k
 
g
a
m
e
(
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
`
)
 
h
a
s
 
n
o
 
h
o
s
t
 
t
o
 
s
h
a
r
e
 
t
h
e
m
,
 
s
o
 
e
a
c
h
 
p
l
a
y
e
r
 
p
l
a
y
s
 
t
h
e
i
r
 
o
w
n
,
 
w
h
i
c
h
 
i
t
s
`
E
x
p
e
c
t
e
d
R
u
l
e
s
D
i
g
e
s
t
`
 
c
o
m
p
a
r
e
s
,
 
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
 
b
a
r
r
i
e
r
 
c
o
m
p
a
r
e
s
 
a
g
a
i
n
;
 
i
t
 
p
l
a
y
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
 
Q
u
e
u
e
,
 
w
h
i
c
h
 
i
t
s
 
p
r
o
b
e
 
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
o
o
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
'
s
O
p
t
i
o
n
s
 
p
a
g
e
 
c
a
n
n
o
t
 
k
e
e
p
 
a
 
l
a
u
n
c
h
 
f
r
o
m
 
s
t
a
r
t
i
n
g
.
 
T
h
e
 
p
r
o
b
e
 
a
l
s
o
 
r
e
p
o
r
t
s
 
t
h
e
 
d
i
g
e
s
t
 
i
n
[
p
a
r
t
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
#
r
u
l
e
s
-
p
a
r
t
s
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
 
e
x
p
l
a
i
n
 
a
 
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
;
 
a
 
l
a
u
n
c
h
 
t
h
e
 
d
i
g
e
s
t
r
e
f
u
s
e
s
 
n
a
m
e
s
 
t
h
i
s
 
g
a
m
e
'
s
 
p
a
r
t
s
 
i
n
 
i
t
s
 
r
e
s
u
l
t
.
 
S
o
 
t
h
e
 
r
o
o
m
'
s
d
o
o
r
,
 
t
h
e
 
n
a
t
i
v
e
 
r
u
l
e
s
 
h
a
s
h
 
(
L
A
N
'
s
 
j
o
i
n
 
c
h
e
c
k
,
 
o
n
l
i
n
e
 
t
h
e
 
r
o
o
m
'
s
 
`
e
x
_
i
n
f
o
`
)
,
 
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
w
i
t
c
h
e
s
 
o
u
t
,
 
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
l
e
s
d
i
g
e
s
t
 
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
 
o
n
e
s
 
e
a
c
h
 
g
a
m
e
 
p
l
a
y
s
.
T
h
e
 
t
w
o
 
c
h
e
c
k
s
 
a
l
s
o
 
r
e
a
d
 
d
i
f
f
e
r
e
n
t
 
f
i
l
e
s
,
 
s
o
 
t
h
e
y
 
c
a
n
 
d
i
s
a
g
r
e
e
 
e
i
t
h
e
r
 
w
a
y
.
 
T
h
e
 
d
o
o
r
(
`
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
i
n
i
_
h
a
s
h
`
,
 
`
0
x
0
0
6
7
9
D
9
0
`
/
`
0
x
0
0
6
7
9
E
D
0
`
/
`
0
x
0
0
6
7
9
E
C
0
`
,
 
c
o
m
p
a
r
e
d
 
o
n
 
L
A
N
 
a
t
`
0
x
0
0
5
E
1
7
1
1
.
.
0
x
0
0
5
E
1
7
4
D
`
 
a
n
d
 
o
n
l
i
n
e
 
a
t
 
`
0
x
0
0
7
9
B
B
1
6
.
.
0
x
0
0
7
9
B
B
A
E
`
)
 
h
a
s
h
e
s
 
t
h
e
 
r
u
l
e
s
 
r
o
o
t
,
e
v
e
r
y
 
m
o
d
e
'
s
 
I
N
I
,
 
C
o
o
p
C
a
m
p
M
D
,
 
A
I
M
D
 
a
n
d
 
A
R
T
M
D
 
w
h
a
t
e
v
e
r
 
m
o
d
e
 
t
h
e
 
r
o
o
m
 
p
l
a
y
s
,
 
b
u
t
 
n
o
L
A
N
G
R
U
L
E
,
 
t
h
e
a
t
e
r
 
I
N
I
,
 
t
h
e
a
t
e
r
 
t
i
l
e
 
o
r
 
o
t
h
e
r
 
f
i
l
e
 
o
f
 
a
 
m
o
d
.
 
V
E
R
A
:
 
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
 
g
a
m
e
'
s
d
o
o
r
 
h
a
s
h
e
s
 
t
h
e
 
A
I
M
D
 
a
 
r
e
t
a
i
l
 
i
n
s
t
a
l
l
 
s
h
i
p
s
,
 
w
h
i
c
h
 
a
 
m
a
t
c
h
 
t
h
a
t
 
s
e
a
t
s
 
n
o
 
c
o
m
p
u
t
e
r
 
r
e
a
d
s
(
a
b
o
v
e
)
.
 
T
h
e
 
d
i
g
e
s
t
(
`
P
r
o
c
e
s
s
A
s
s
e
t
s
:
:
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
d
i
g
e
s
t
`
)
 
c
o
v
e
r
s
 
o
n
l
y
 
t
h
e
 
m
o
d
e
 
p
l
a
y
e
d
,
 
a
n
d
 
a
d
d
s
L
A
N
G
R
U
L
E
,
 
t
h
e
 
t
h
e
a
t
e
r
 
I
N
I
s
 
(
a
 
m
o
d
'
s
 
w
i
t
h
 
i
t
s
 
c
h
a
n
g
e
d
 
t
i
l
e
s
,
 
e
l
s
e
 
t
h
e
 
r
e
t
a
i
l
 
c
o
p
i
e
s
)
,
 
t
h
e
s
w
i
t
c
h
e
s
 
a
n
d
 
a
 
m
o
d
'
s
 
o
t
h
e
r
 
f
i
l
e
s
.
S
o
 
a
 
p
l
a
y
e
r
 
w
h
o
s
e
 
o
n
l
y
 
c
h
a
n
g
e
 
i
s
 
a
n
o
t
h
e
r
 
m
o
d
e
'
s
 
I
N
I
 
i
s
 
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
j
o
i
n
 
t
h
o
u
g
h
 
t
h
e
m
a
t
c
h
 
w
o
u
l
d
 
a
g
r
e
e
,
 
a
n
d
 
o
n
e
 
w
h
o
s
e
 
m
o
d
'
s
 
t
h
e
a
t
e
r
 
I
N
I
 
o
r
 
t
i
l
e
s
 
d
i
f
f
e
r
 
i
s
 
l
e
t
 
i
n
 
a
n
d
 
r
e
f
u
s
e
d
 
a
t
t
h
e
 
s
t
a
r
t
.
 
T
h
i
s
 
i
s
 
k
e
p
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
:
 
t
h
e
 
d
o
o
r
 
i
s
 
g
a
m
e
m
d
'
s
 
a
d
m
i
s
s
i
o
n
 
c
h
e
c
k
,
 
w
h
i
c
h
r
e
l
e
a
s
e
d
 
g
a
m
e
s
 
r
e
l
y
 
o
n
.
 
W
h
e
n
 
t
h
e
 
d
o
o
r
s
t
i
l
l
 
r
e
f
u
s
e
s
 
a
 
j
o
i
n
 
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
u
l
e
s
 
f
i
l
e
s
 
d
i
f
f
e
r
,
 
o
r
 
t
h
e
 
d
i
g
e
s
t
 
a
 
s
t
a
r
t
,
 
e
a
c
h
 
g
a
m
e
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
e
 
o
r
i
g
i
n
a
l
 
g
a
m
e
,
 
i
t
s
 
m
o
d
,
 
`
c
o
n
f
i
g
.
t
o
m
l
`
'
s
 
I
N
I
 
r
o
o
t
s
,
 
i
t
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
 
w
h
e
r
e
 
i
t
 
d
e
c
i
d
e
s
 
w
h
i
c
h
 
g
a
m
e
 
o
p
e
n
s
 
a
n
d
 
c
h
a
n
g
e
d
 
g
a
m
e
 
f
i
l
e
s
 
(
`
a
g
r
e
e
m
e
n
t
:
:
o
r
i
g
i
n
a
l
_
g
a
m
e
_
c
h
a
n
g
e
s
`
)
,
o
r
 
t
h
a
t
 
i
t
 
p
l
a
y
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
 
(
`
a
g
r
e
e
m
e
n
t
:
:
r
u
l
e
s
_
d
i
f
f
e
r
_
t
e
x
t
`
)
;
r
e
t
a
i
l
'
s
 
t
e
x
t
 
f
o
r
 
i
t
 
s
e
n
d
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
 
t
o
 
W
e
s
t
w
o
o
d
.
 
N
o
t
h
i
n
g
 
m
o
r
e
 
i
s
 
e
x
c
h
a
n
g
e
d
 
f
o
r
t
h
a
t
.
 
A
 
g
a
m
e
 
o
f
 
a
n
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
 
i
s
 
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
 
f
i
r
s
t
,
 
s
o
 
n
o
 
r
e
l
e
a
s
e
d
g
a
m
e
 
r
e
a
d
s
 
`
h
o
s
t
_
r
u
l
e
s
`
;
 
a
 
l
o
b
b
y
 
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
 
f
i
e
l
d
 
w
i
t
h
 
4
0
0
`
i
n
v
a
l
i
d
_
o
p
t
i
o
n
s
`
,
 
a
n
d
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
d
r
o
p
s
 
t
h
e
 
r
o
o
m
'
s
 
r
u
l
e
s
,
 
s
a
y
s
 
s
o
,
 
a
n
d
 
i
t
s
 
r
o
o
m
p
l
a
y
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
m
.
 
A
 
r
o
l
l
b
a
c
k
 
p
a
s
t
 
i
t
 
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
 
r
o
o
m
 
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
.
 
T
h
e
 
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
 
c
a
m
e
 
l
a
t
e
r
,
 
a
s
`
h
o
s
t
_
r
u
l
e
s
.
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
l
i
m
i
t
`
 
(
2
 
t
o
 
2
0
)
:
 
a
n
 
o
l
d
e
r
 
g
u
e
s
t
 
c
a
n
n
o
t
 
r
e
a
d
 
o
p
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
a
r
r
y
i
t
,
 
i
n
 
a
 
r
o
o
m
 
t
h
a
t
 
c
a
n
n
o
t
 
s
t
a
r
t
 
a
s
 
i
t
s
 
p
l
a
y
e
r
s
'
 
v
e
r
s
i
o
n
s
 
d
i
f
f
e
r
,
 
a
n
d
 
a
n
 
o
l
d
e
r
 
L
A
N
 
g
u
e
s
t
i
s
 
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
.
 
A
 
l
o
b
b
y
 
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
 
f
i
e
l
d
;
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
t
u
r
n
s
 
t
h
e
 
l
i
m
i
t
 
o
f
f
,
 
s
a
y
s
 
s
o
 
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
s
 
o
p
t
i
o
n
s
 
a
g
a
i
n
 
w
i
t
h
 
i
t
s
 
o
t
h
e
r
 
r
u
l
e
s
.
 
A
r
o
l
l
b
a
c
k
 
p
a
s
t
 
i
t
 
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
 
r
o
o
m
 
w
i
t
h
o
u
t
 
i
t
,
 
a
s
 
o
f
f
l
i
n
e
 
g
a
m
e
s
 
t
h
e
n
 
d
o
.
T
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
r
o
d
u
c
t
i
o
n
 
Q
u
e
u
e
 
c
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
a
t
,
 
a
s
`
h
o
s
t
_
r
u
l
e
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
q
u
e
u
e
`
 
(
`
t
r
u
e
`
,
 
l
e
f
t
 
o
u
t
 
w
h
i
l
e
 
o
f
f
)
.
 
A
n
 
o
l
d
e
r
 
g
u
e
s
t
c
a
n
n
o
t
 
r
e
a
d
 
o
p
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
a
r
r
y
 
i
t
,
 
i
n
 
a
 
r
o
o
m
 
t
h
a
t
 
c
a
n
n
o
t
 
s
t
a
r
t
 
a
s
 
i
t
s
 
p
l
a
y
e
r
s
'
v
e
r
s
i
o
n
s
 
d
i
f
f
e
r
,
 
a
n
d
 
a
n
 
o
l
d
e
r
 
L
A
N
 
g
u
e
s
t
 
i
s
 
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
.
 
A
 
l
o
b
b
y
 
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
 
l
i
s
t
s
 
m
a
t
c
h
e
s
,
 
s
o
 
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
 
c
h
e
c
k
 
t
h
a
t
 
r
e
t
i
r
e
s
 
t
h
e
 
o
l
d
e
r
 
r
u
l
e
s
 
c
a
n
n
o
t
t
e
l
l
 
i
t
 
a
p
a
r
t
:
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
t
u
r
n
s
 
t
h
e
 
q
u
e
u
e
 
o
f
f
 
w
h
e
n
e
v
e
r
 
t
h
e
 
l
o
b
b
y
 
r
e
f
u
s
e
s
 
o
p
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
a
r
r
y
 
i
t
,
 
s
a
y
s
 
s
o
 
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
s
 
o
p
t
i
o
n
s
 
a
g
a
i
n
 
w
i
t
h
 
i
t
s
 
o
t
h
e
r
 
r
u
l
e
s
(
`
s
h
e
l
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
s
e
t
u
p
:
:
l
o
b
b
y
_
r
e
f
u
s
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
q
u
e
u
e
`
)
.
 
A
 
r
o
l
l
b
a
c
k
 
o
f
 
t
h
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
e
v
e
r
y
 
r
o
o
m
 
w
i
t
h
o
u
t
 
i
t
;
 
a
 
r
o
l
l
b
a
c
k
 
o
f
 
t
h
e
 
l
o
b
b
y
 
r
e
f
u
s
e
s
 
i
t
 
a
g
a
i
n
,
 
w
h
i
c
h
 
t
h
e
 
h
o
s
t
'
s
g
a
m
e
 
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
a
m
e
 
w
a
y
.
T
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
 
[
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
]
(
a
r
e
s
.
m
d
#
t
h
e
-
a
r
e
s
-
s
e
t
t
i
n
g
)
 
(
`
[
V
E
R
A
]
 
A
r
e
s
=
`
,
 
o
r
 
a
 
l
a
u
n
c
h
f
i
l
e
'
s
 
`
[
S
e
t
t
i
n
g
s
]
 
A
r
e
s
=
`
)
 
i
s
 
n
o
t
 
a
 
r
o
o
m
 
r
u
l
e
:
 
l
i
k
e
 
t
h
e
 
m
o
d
,
 
e
a
c
h
 
g
a
m
e
 
r
e
a
d
s
 
i
t
 
a
t
 
s
t
a
r
t
a
n
d
 
p
l
a
y
s
 
i
t
s
 
o
w
n
.
 
T
h
e
 
r
u
l
e
s
 
d
i
g
e
s
t
 
c
o
u
n
t
s
 
i
t
 
o
n
l
y
 
w
h
e
r
e
 
i
t
 
d
e
c
i
d
e
s
 
w
h
i
c
h
 
g
a
m
e
 
o
p
e
n
s
(
`
A
r
e
s
S
e
t
t
i
n
g
:
:
w
h
e
r
e
_
i
t
_
d
e
c
i
d
e
s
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
A
s
s
e
t
s
:
:
a
g
r
e
e
d
_
a
r
e
s
_
s
e
t
t
i
n
g
`
)
:
 
O
n
,
 
w
h
i
c
h
 
m
a
k
e
s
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
n
 
A
r
e
s
 
g
a
m
e
 
a
n
d
 
a
d
d
s
 
t
h
e
 
b
y
t
e
 
a
 
m
o
u
n
t
e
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
 
a
d
d
s
,
 
u
n
l
e
s
s
 
A
u
t
o
 
m
o
u
n
t
s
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
 
t
o
o
 
(
a
 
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
 
w
i
t
h
 
o
n
e
 
i
n
 
r
e
a
c
h
)
;
 
a
n
d
 
O
f
f
,
 
w
h
i
c
h
 
a
d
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
d
s
,
 
o
n
l
y
 
w
h
e
n
 
A
u
t
o
 
w
o
u
l
d
 
m
o
u
n
t
 
i
t
 
o
r
 
t
h
e
 
g
a
m
e
'
s
 
o
w
n
 
r
u
l
e
s
 
(
t
h
e
 
R
u
l
e
s
 
r
o
o
t
,
 
a
m
o
d
'
s
 
L
A
N
G
R
U
L
E
)
 
h
o
l
d
 
a
n
 
A
r
e
s
 
k
e
y
 
t
h
a
t
 
O
f
f
 
k
e
e
p
s
 
f
r
o
m
 
t
u
r
n
i
n
g
 
A
r
e
s
 
o
n
.
 
A
u
t
o
,
 
a
n
d
 
a
s
e
t
t
i
n
g
 
t
h
a
t
 
o
p
e
n
s
 
t
h
e
 
g
a
m
e
 
A
u
t
o
 
o
p
e
n
s
,
 
a
d
d
s
 
n
o
t
h
i
n
g
:
 
a
 
p
l
a
y
e
r
 
s
e
t
 
t
o
 
O
f
f
 
p
l
a
y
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
 
g
a
m
e
 
w
i
t
h
 
p
l
a
y
e
r
s
 
s
e
t
 
t
o
 
A
u
t
o
,
 
a
n
d
 
o
n
e
 
s
e
t
 
t
o
 
O
n
 
p
l
a
y
s
 
a
 
m
o
d
 
t
h
a
t
 
s
h
i
p
s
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
 
w
i
t
h
 
t
h
e
m
.
 
A
 
p
l
a
y
e
r
 
w
h
o
s
e
 
s
e
t
t
i
n
g
 
d
o
e
s
 
d
e
c
i
d
e
 
t
h
e
 
g
a
m
e
 
i
s
 
r
e
f
u
s
e
d
 
i
n
 
t
h
e
r
o
o
m
,
 
a
n
d
 
t
h
a
t
 
g
a
m
e
'
s
 
t
e
x
t
 
n
a
m
e
s
 
t
h
e
 
s
e
t
t
i
n
g
 
(
`
a
g
r
e
e
m
e
n
t
:
:
o
w
n
_
c
h
a
n
g
e
s
_
t
e
x
t
`
)
.
 
O
f
f
 
a
l
s
o
k
e
e
p
s
 
a
 
m
o
d
e
'
s
 
o
r
 
a
 
m
a
p
'
s
 
A
r
e
s
 
k
e
y
 
f
r
o
m
 
t
u
r
n
i
n
g
 
A
r
e
s
 
o
n
,
 
w
h
i
c
h
 
n
o
 
r
o
o
m
 
k
n
o
w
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
m
a
t
c
h
 
l
o
a
d
s
:
 
e
a
c
h
 
g
a
m
e
 
a
d
d
s
 
w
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
e
 
m
a
t
c
h
 
i
t
 
l
o
a
d
e
d
 
t
o
 
t
h
e
 
r
u
l
e
s
 
i
t
s
s
t
a
r
t
 
c
e
r
t
i
f
i
e
s
 
(
`
a
g
r
e
e
m
e
n
t
:
:
s
t
a
r
t
_
r
u
l
e
s
`
)
,
 
s
o
 
t
h
o
s
e
 
p
l
a
y
e
r
s
 
a
r
e
 
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
s
t
a
r
t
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
e
t
 
t
o
 
O
f
f
 
n
a
m
e
s
 
i
t
s
 
s
e
t
t
i
n
g
 
t
h
e
r
e
 
(
`
a
g
r
e
e
m
e
n
t
:
:
s
t
a
r
t
_
c
h
a
n
g
e
s
_
t
e
x
t
`
)
.
 
T
h
e
o
t
h
e
r
 
p
l
a
y
e
r
s
'
 
g
a
m
e
s
 
c
a
n
n
o
t
 
t
e
l
l
 
w
h
y
 
a
n
d
 
s
a
y
 
o
n
l
y
 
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
 
g
a
m
e
 
d
i
f
f
e
r
s
.
 
N
o
t
h
i
n
g
 
n
e
w
i
s
 
e
x
c
h
a
n
g
e
d
.
 
A
 
g
a
m
e
 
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
 
t
h
i
s
 
i
s
 
a
n
o
t
h
e
r
 
v
e
r
s
i
o
n
 
a
n
d
 
i
s
 
r
e
f
u
s
e
d
 
b
y
 
t
h
e
 
b
u
i
l
d
c
h
e
c
k
 
f
i
r
s
t
;
 
a
 
r
o
l
l
b
a
c
k
 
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
 
s
e
t
t
i
n
g
 
i
t
s
e
l
f
 
a
g
a
i
n
,
 
a
n
d
 
o
n
e
 
p
a
s
t
 
t
h
e
 
s
e
t
t
i
n
g
r
e
a
d
s
 
n
o
n
e
 
a
n
d
 
p
l
a
y
s
 
A
u
t
o
.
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
 
(
`
[
V
E
R
A
]
 
R
A
2
M
o
d
e
=
`
 
o
r
 
`
-
r
a
2
`
)
 
i
s
 
n
o
t
 
a
 
r
o
o
m
 
r
u
l
e
 
e
i
t
h
e
r
:
 
e
a
c
h
g
a
m
e
 
r
e
a
d
s
 
i
t
 
a
t
 
s
t
a
r
t
,
 
a
n
d
 
i
t
 
a
d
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
d
s
 
t
o
 
t
h
e
 
r
u
l
e
s
 
d
i
g
e
s
t
(
`
P
r
o
c
e
s
s
A
s
s
e
t
s
:
:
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
d
i
g
e
s
t
`
)
 
a
n
d
 
`
r
a
2
:
 
t
r
u
e
`
 
t
o
 
t
h
e
 
r
u
l
e
s
 
p
a
r
t
s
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
 
i
n
 
R
A
2
 
M
o
d
e
 
i
s
 
r
e
f
u
s
e
d
 
i
n
 
a
 
r
o
o
m
 
o
f
 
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
 
p
l
a
y
e
r
s
 
a
n
d
 
i
t
s
 
g
a
m
e
 
n
a
m
e
s
 
t
h
e
s
e
t
t
i
n
g
.
 
I
t
s
 
`
V
e
r
a
-
C
h
a
n
g
e
s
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
 
`
i
n
i
_
r
o
o
t
s
:
 
t
r
u
e
`
,
 
a
 
k
e
y
 
l
o
b
b
i
e
s
 
a
n
d
 
o
l
d
e
r
 
g
a
m
e
s
a
l
r
e
a
d
y
 
k
n
o
w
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
 
n
e
w
 
i
s
 
e
x
c
h
a
n
g
e
d
;
 
t
h
i
s
 
v
e
r
s
i
o
n
'
s
 
`
L
o
b
b
y
C
h
a
n
g
e
I
n
i
R
o
o
t
s
`
 
t
e
x
t
n
a
m
e
s
 
R
A
2
 
M
o
d
e
 
w
i
t
h
 
t
h
e
 
I
N
I
 
f
i
l
e
s
.
 
A
n
 
o
l
d
e
r
 
g
a
m
e
 
r
e
a
d
s
 
n
o
 
R
A
2
 
M
o
d
e
 
a
n
d
 
p
l
a
y
s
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
;
 
i
t
 
h
a
s
 
a
n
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
 
a
n
d
 
i
s
 
r
e
f
u
s
e
d
 
b
y
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
 
f
i
r
s
t
.
U
n
t
i
l
 
V
E
R
A
R
U
L
E
S
.
I
N
I
 
w
a
s
 
r
e
t
i
r
e
d
 
f
o
r
 
[
N
e
w
 
M
o
d
]
(
m
o
d
d
i
n
g
.
m
d
#
s
t
a
r
t
-
a
-
n
e
w
-
m
o
d
)
,
 
`
h
o
s
t
_
r
u
l
e
s
`
a
l
s
o
 
c
a
r
r
i
e
d
 
t
h
e
 
h
o
s
t
'
s
 
f
i
l
e
 
a
s
 
`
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
`
.
 
T
h
i
s
 
v
e
r
s
i
o
n
 
n
e
v
e
r
 
s
e
n
d
s
 
i
t
,
 
a
n
d
r
e
f
u
s
e
s
 
a
 
r
o
o
m
 
o
r
 
a
 
r
e
p
l
a
y
 
w
h
o
s
e
 
`
h
o
s
t
_
r
u
l
e
s
`
 
s
t
i
l
l
 
h
a
s
 
i
t
:
 
a
n
 
o
l
d
e
r
 
h
o
s
t
'
s
 
r
o
o
m
 
i
s
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
 
b
e
f
o
r
e
 
t
h
a
t
,
 
a
n
d
 
a
n
 
o
l
d
e
r
 
r
e
p
l
a
y
 
p
l
a
y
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
 
a
n
d
 
f
a
i
l
s
i
t
s
 
r
u
l
e
s
 
c
h
e
c
k
.
 
A
 
g
u
e
s
t
 
o
f
 
a
n
 
o
l
d
e
r
 
v
e
r
s
i
o
n
 
i
s
 
r
e
f
u
s
e
d
 
a
t
 
t
h
e
 
b
u
i
l
d
 
c
h
e
c
k
.
 
T
h
e
 
l
o
b
b
y
s
t
i
l
l
 
a
c
c
e
p
t
s
 
t
h
e
 
f
i
e
l
d
,
 
s
o
 
a
 
r
o
l
l
b
a
c
k
 
n
e
e
d
s
 
n
o
 
l
o
b
b
y
 
c
h
a
n
g
e
;
 
a
 
r
o
l
l
e
d
-
b
a
c
k
 
g
a
m
e
 
r
e
a
d
s
`
V
E
R
A
R
U
L
E
S
.
I
N
I
`
 
a
g
a
i
n
.
#
#
#
 
W
a
t
c
h
i
n
g
A
 
p
l
a
y
e
r
 
i
n
 
V
E
R
A
'
s
 
o
n
l
i
n
e
 
l
o
b
b
y
 
c
a
n
 
w
a
t
c
h
 
a
 
m
a
t
c
h
 
b
e
i
n
g
 
p
l
a
y
e
d
 
(
V
E
R
A
'
s
;
 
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
 
t
h
i
n
g
)
.
 
T
h
e
 
g
a
m
e
 
l
i
s
t
 
s
h
o
w
s
 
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
 
r
o
o
m
s
,
 
t
a
g
g
e
d
 
W
a
t
c
h
,
w
i
t
h
 
h
o
w
 
m
a
n
y
 
w
a
t
c
h
 
e
a
c
h
 
o
u
t
 
o
f
 
t
h
e
 
1
0
 
i
t
 
t
a
k
e
s
;
 
J
o
i
n
 
o
n
 
o
n
e
 
a
s
k
s
 
t
h
e
 
l
o
b
b
y
 
t
o
 
`
w
a
t
c
h
`
i
t
.
 
W
h
i
c
h
 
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
 
i
s
 
i
t
s
 
r
u
l
e
(
[
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
#
w
a
t
c
h
i
n
g
)
)
.
 
C
r
e
a
t
e
 
G
a
m
e
 
s
t
a
r
t
s
 
W
a
t
c
h
i
n
g
 
o
n
 
L
i
v
e
.
T
h
e
 
h
o
s
t
 
c
a
n
 
a
l
s
o
 
c
h
o
o
s
e
 
a
 
t
w
o
-
m
i
n
u
t
e
 
d
e
l
a
y
 
o
r
 
t
u
r
n
 
W
a
t
c
h
i
n
g
 
o
f
f
.
 
T
h
e
 
n
e
x
t
r
o
o
m
 
u
s
e
s
 
t
h
e
 
h
o
s
t
'
s
 
l
a
s
t
 
c
o
n
f
i
r
m
e
d
 
c
h
o
i
c
e
 
i
n
 
t
h
e
 
s
a
m
e
 
s
e
s
s
i
o
n
.
 
Q
u
i
c
k
 
M
a
t
c
h
 
a
n
d
 
r
a
n
k
e
d
g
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
 
h
a
v
e
 
a
 
t
w
o
-
m
i
n
u
t
e
 
v
i
e
w
i
n
g
 
d
e
l
a
y
.
A
 
l
o
n
e
 
o
b
s
e
r
v
e
r
 
n
o
r
m
a
l
l
y
 
p
l
a
y
s
 
a
n
 
A
I
 
m
a
t
c
h
 
l
o
c
a
l
l
y
,
 
s
o
 
t
h
e
r
e
 
i
s
 
n
o
 
s
t
r
e
a
m
 
f
o
r
o
t
h
e
r
s
 
t
o
 
w
a
t
c
h
 
(
[
a
b
o
v
e
]
(
#
c
u
r
r
e
n
t
-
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
-
p
a
t
h
)
)
.
 
T
o
 
m
a
k
e
 
i
t
 
w
a
t
c
h
a
b
l
e
,
 
t
h
e
r
o
o
m
 
m
u
s
t
 
a
l
l
o
w
 
w
a
t
c
h
i
n
g
,
 
t
h
e
 
o
b
s
e
r
v
e
r
'
s
 
g
a
m
e
 
m
u
s
t
 
a
d
v
e
r
t
i
s
e
 
`
V
e
r
a
-
W
a
t
c
h
-
A
I
:
 
1
`
a
t
 
s
i
g
n
-
i
n
,
 
a
n
d
 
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
 
r
e
l
a
y
 
m
u
s
t
 
h
a
v
e
 
b
o
t
h
 
`
w
a
t
c
h
:
 
t
r
u
e
`
 
a
n
d
`
o
r
d
e
r
e
d
_
a
l
o
n
e
:
 
t
r
u
e
`
 
i
n
 
t
h
e
 
l
o
b
b
y
'
s
 
f
l
e
e
t
 
c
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
.
W
h
e
n
 
a
l
l
 
t
h
r
e
e
 
a
p
p
l
y
,
 
t
h
e
 
l
o
b
b
y
 
s
e
t
s
 
V
O
2
C
 
f
l
a
g
s
 
b
i
t
 
1
(
`
O
r
d
e
r
i
n
g
C
e
r
t
i
f
i
c
a
t
e
:
:
o
r
d
e
r
e
d
_
a
l
o
n
e
`
)
.
 
T
h
e
 
r
e
l
a
y
 
t
h
e
n
 
o
r
d
e
r
s
 
t
h
a
t
 
o
n
e
 
s
o
u
r
c
e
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
 
p
l
a
y
s
 
t
h
r
o
u
g
h
 
i
t
 
w
i
t
h
 
t
h
e
 
u
s
u
a
l
 
c
o
m
m
a
n
d
 
l
e
a
d
 
t
i
m
e
(
`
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
r
e
l
a
y
_
c
l
o
c
k
`
)
.
 
E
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
 
a
 
w
a
t
c
h
e
r
,
 
t
h
e
 
m
a
t
c
h
 
h
o
l
d
s
 
a
 
r
e
l
a
y
o
r
d
e
r
i
n
g
 
r
o
o
m
 
a
n
d
 
j
o
u
r
n
a
l
,
 
a
n
d
 
l
o
s
i
n
g
 
t
h
e
 
r
e
l
a
y
 
e
n
d
s
 
i
t
.
 
D
e
s
k
t
o
p
 
a
n
d
 
b
r
o
w
s
e
r
 
g
a
m
e
s
a
d
v
e
r
t
i
s
e
 
i
t
;
 
a
 
g
a
m
e
 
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
 
k
e
e
p
s
 
l
o
c
a
l
 
p
l
a
y
 
f
o
r
 
a
 
l
o
n
e
 
o
b
s
e
r
v
e
r
.
T
h
e
 
l
o
b
b
y
'
s
 
g
r
a
n
t
 
c
a
r
r
i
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
'
s
 
s
t
a
r
t
,
 
i
t
s
 
o
p
t
i
o
n
s
 
a
n
d
 
a
 
w
a
t
c
h
 
t
i
c
k
e
t
.
 
T
h
e
w
a
t
c
h
e
r
'
s
 
g
a
m
e
 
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
p
 
a
s
 
a
 
g
u
e
s
t
 
d
o
e
s
 
a
n
d
 
c
h
e
c
k
s
 
t
h
a
t
 
i
t
s
 
v
e
r
s
i
o
n
 
a
n
d
 
r
u
l
e
s
d
i
g
e
s
t
 
a
r
e
 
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
'
.
 
I
t
 
c
a
n
 
d
o
w
n
l
o
a
d
 
a
 
s
t
o
c
k
 
a
u
t
h
o
r
e
d
 
m
a
p
 
a
n
d
 
u
s
e
s
 
t
h
e
l
o
c
a
l
l
y
 
i
n
s
t
a
l
l
e
d
 
s
e
r
i
e
s
 
f
o
r
 
a
 
c
a
m
p
a
i
g
n
.
 
I
t
 
t
h
e
n
 
j
o
i
n
s
 
t
h
e
 
r
e
l
a
y
 
a
s
 
a
 
w
a
t
c
h
e
r
 
(
`
l
i
v
e
_
s
e
r
v
i
c
e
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
w
a
t
c
h
`
,
`
p
o
l
l
_
w
a
t
c
h
`
)
:
 
a
 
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
s
s
i
o
n
 
t
h
a
t
 
p
u
l
l
s
 
t
h
e
 
m
a
t
c
h
'
s
 
s
t
r
e
a
m
 
f
r
o
m
 
i
t
s
 
f
i
r
s
t
 
f
r
a
m
e
,
h
e
l
d
 
b
a
c
k
 
b
y
 
t
h
e
 
d
e
l
a
y
.
 
R
e
c
e
i
v
i
n
g
 
t
h
e
 
g
r
a
n
t
 
e
n
d
s
 
t
h
e
 
l
o
b
b
y
 
r
e
q
u
e
s
t
'
s
 
w
a
i
t
.
 
T
h
e
 
m
a
p
d
o
w
n
l
o
a
d
 
a
n
d
 
r
e
l
a
y
 
c
o
n
n
e
c
t
i
o
n
 
e
a
c
h
 
k
e
e
p
 
t
h
e
i
r
 
o
w
n
 
d
e
a
d
l
i
n
e
.
 
I
f
 
t
h
e
 
s
e
t
u
p
 
c
a
n
n
o
t
s
t
a
r
t
,
 
t
h
e
 
g
a
m
e
 
r
e
l
e
a
s
e
s
 
t
h
e
 
w
a
t
c
h
 
g
r
a
n
t
 
w
i
t
h
`
u
n
w
a
t
c
h
`
 
a
n
d
 
s
h
o
w
s
 
t
h
e
 
f
a
i
l
u
r
e
 
i
n
 
t
h
e
 
l
o
b
b
y
.
 
A
 
w
a
t
c
h
e
r
 
o
n
l
y
 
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
r
e
a
m
(
r
e
l
a
y
 
R
E
A
D
M
E
,
 
"
W
a
t
c
h
e
r
s
"
)
.
 
I
t
 
l
o
a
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
 
a
s
 
a
 
r
e
t
u
r
n
i
n
g
 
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
,
 
w
i
t
h
 
n
o
p
r
o
g
r
e
s
s
 
r
e
p
o
r
t
s
 
a
n
d
 
n
o
b
o
d
y
 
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
,
 
a
n
d
 
t
h
e
n
 
p
l
a
y
s
 
t
h
e
 
s
t
r
e
a
m
'
s
 
f
r
a
m
e
s
.
 
U
n
t
i
l
i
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
 
m
a
t
c
h
'
s
 
d
e
l
a
y
e
d
 
p
r
e
s
e
n
t
 
i
t
 
r
u
n
s
 
t
h
e
m
 
a
t
 
s
p
e
e
d
,
 
i
n
 
p
a
s
s
e
s
 
o
f
 
u
p
 
t
o
 
5
0
 
m
s
a
 
p
i
c
t
u
r
e
 
w
h
e
r
e
 
a
 
r
e
t
u
r
n
i
n
g
 
p
l
a
y
e
r
'
s
 
s
t
o
p
 
a
t
 
8
 
f
r
a
m
e
s
 
o
r
 
8
 
m
s
,
 
s
a
y
s
 
C
a
t
c
h
i
n
g
 
u
p
,
 
a
n
d
k
e
e
p
s
 
i
t
s
 
s
o
u
n
d
s
 
o
f
f
.
 
I
t
 
k
e
e
p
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
 
i
t
 
h
a
s
 
r
e
a
d
 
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
 
r
e
t
u
r
n
i
n
g
 
p
l
a
y
e
r
'
s
6
4
,
 
s
o
 
a
 
l
o
n
g
 
m
a
t
c
h
 
i
s
 
r
e
a
d
 
t
o
 
i
t
s
 
e
n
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
 
r
e
l
a
y
 
f
o
r
g
e
t
s
 
i
t
,
 
3
0
0
 
s
e
c
o
n
d
s
 
a
f
t
e
r
t
h
e
 
e
n
d
.
 
I
t
 
c
h
e
c
k
s
 
i
t
s
 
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
s
t
 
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
s
 
a
l
l
 
p
l
a
y
e
r
s
 
r
e
p
o
r
t
e
d
a
l
i
k
e
 
a
n
d
 
s
t
o
p
s
 
w
i
t
h
 
t
h
e
 
u
s
u
a
l
 
m
e
s
s
a
g
e
 
w
h
e
n
 
t
h
e
y
 
d
i
f
f
e
r
.
A
 
r
e
l
a
y
 
w
a
t
c
h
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
 
c
o
n
n
e
c
t
i
o
n
 
e
n
t
r
y
 
i
n
 
t
h
e
 
s
e
s
s
i
o
n
 
r
o
s
t
e
r
.
 
T
h
e
 
r
o
s
t
e
r
o
f
 
p
l
a
y
i
n
g
 
s
o
u
r
c
e
s
 
s
t
i
l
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
 
n
o
d
e
s
.
 
D
i
r
e
c
t
 
L
A
N
 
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
r
o
u
g
h
 
t
h
e
 
c
l
a
s
s
i
c
 
O
b
s
e
r
v
e
r
 
H
o
u
s
e
,
 
a
s
 
d
o
 
c
l
a
s
s
i
c
 
W
O
L
 
a
n
d
 
S
k
i
r
m
i
s
h
.
 
A
 
c
o
n
n
e
c
t
i
o
n
w
a
t
c
h
e
r
 
h
a
s
 
n
o
 
n
o
d
e
,
 
c
o
m
m
a
n
d
 
s
o
u
r
c
e
,
 
o
r
 
H
o
u
s
e
 
a
n
d
c
o
n
t
r
i
b
u
t
e
s
 
n
o
 
p
r
o
g
r
e
s
s
,
 
r
e
a
d
i
n
e
s
s
,
 
o
r
 
r
e
t
r
y
 
v
o
t
e
.
 
I
t
 
b
o
r
r
o
w
s
 
a
 
p
l
a
y
e
r
'
s
 
s
i
g
h
t
,
s
i
d
e
b
a
r
,
 
c
r
e
d
i
t
s
 
a
n
d
 
s
o
u
n
d
s
.
 
E
v
e
r
y
 
H
o
u
s
e
 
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
o
g
 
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
 
w
o
r
l
d
,
 
s
o
 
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
'
s
 
m
a
p
 
a
n
d
r
a
d
a
r
 
s
h
o
w
 
t
h
a
t
 
H
o
u
s
e
'
s
,
 
a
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
 
s
e
e
s
 
t
h
e
m
.
 
W
h
e
r
e
 
o
n
l
y
 
A
I
 
p
l
a
y
,
 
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
s
e
r
v
e
r
'
s
 
s
e
a
t
 
(
`
l
i
v
e
_
s
e
r
v
i
c
e
:
:
f
o
l
l
o
w
e
d
_
u
s
e
r
`
)
 
a
n
d
 
s
e
e
s
 
w
h
a
t
 
t
h
a
t
 
o
b
s
e
r
v
e
r
 
s
e
e
s
:
t
h
e
 
o
b
s
e
r
v
e
r
'
s
 
s
i
d
e
b
a
r
 
a
n
d
 
t
h
e
 
w
h
o
l
e
 
m
a
p
;
 
T
a
b
 
t
h
e
n
 
h
a
s
 
n
o
 
p
l
a
y
e
r
 
t
o
 
f
o
l
l
o
w
 
a
n
d
 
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
 
I
t
 
s
e
n
d
s
 
n
o
t
h
i
n
g
 
i
n
 
t
h
a
t
 
s
e
a
t
 
e
i
t
h
e
r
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
w
a
t
c
h
e
r
`
)
:
 
t
h
e
f
o
l
l
o
w
e
d
 
p
l
a
y
e
r
'
s
 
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
 
a
n
o
t
h
e
r
 
g
a
m
e
'
s
 
t
o
 
i
t
,
 
s
o
 
t
h
e
i
r
 
O
p
t
i
o
n
s
 
o
p
e
n
s
 
n
o
t
h
i
n
g
 
a
n
d
t
h
e
i
r
 
l
e
a
v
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
 
n
o
 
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
 
e
n
d
s
 
t
h
e
 
o
t
h
e
r
 
p
l
a
y
e
r
s
'
 
m
a
t
c
h
.
 
T
a
b
 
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
e
x
t
 
p
l
a
y
e
r
 
s
t
i
l
l
 
i
n
 
t
h
e
 
m
a
t
c
h
,
 
i
n
 
H
o
u
s
e
 
o
r
d
e
r
,
 
a
l
s
o
 
w
h
i
l
e
 
a
 
f
r
a
m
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
s
t
r
e
a
m
 
(
`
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
w
a
t
c
h
i
n
g
`
)
:
 
o
n
l
i
n
e
 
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
 
H
o
u
s
e
 
o
n
l
y
 
c
h
o
o
s
e
s
 
t
h
i
s
 
g
a
m
e
'
s
v
i
e
w
 
a
n
d
 
r
e
s
u
l
t
,
 
s
o
 
f
o
l
l
o
w
i
n
g
 
r
e
b
u
i
l
d
s
 
j
u
s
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
'
 
o
w
n
e
r
 
a
n
d
 
d
i
s
c
o
v
e
r
y
 
b
y
t
e
s
 
f
r
o
m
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
 
e
v
e
r
y
 
p
l
a
y
e
r
'
s
 
g
a
m
e
 
k
e
e
p
s
 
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
f
o
l
l
o
w
_
h
o
u
s
e
`
)
.
 
A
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
l
a
y
e
r
,
 
T
a
b
 
s
h
o
w
s
 
t
h
e
 
o
b
s
e
r
v
e
r
'
s
 
s
i
d
e
b
a
r
 
a
s
 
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
 
i
n
 
t
h
e
 
r
o
o
m
 
s
e
e
s
 
i
t
:
 
e
a
c
h
p
l
a
y
e
r
'
s
 
n
a
m
e
,
 
k
i
l
l
s
,
 
u
n
i
t
s
 
a
n
d
 
m
o
n
e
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
m
e
 
p
l
a
y
e
d
 
o
n
 
t
h
e
 
c
r
e
d
i
t
s
 
c
o
u
n
t
e
r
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
o
b
s
e
r
v
e
`
)
,
 
w
i
t
h
 
t
h
e
 
w
h
o
l
e
 
m
a
p
 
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
 
t
h
e
 
r
a
d
a
r
.
 
T
h
e
 
w
o
r
l
d
k
e
e
p
s
 
t
h
e
 
l
a
s
t
 
p
l
a
y
e
r
'
s
 
H
o
u
s
e
 
f
o
r
 
s
o
u
n
d
s
 
a
n
d
 
r
a
d
a
r
 
p
o
w
e
r
.
 
T
h
e
 
n
e
x
t
 
T
a
b
 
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
 
f
i
r
s
t
 
p
l
a
y
e
r
 
a
g
a
i
n
,
 
w
i
t
h
 
t
h
e
i
r
s
i
g
h
t
.
 
A
 
w
a
t
c
h
e
r
 
g
i
v
e
s
 
n
o
 
o
r
d
e
r
s
:
 
i
t
s
 
i
n
p
u
t
 
i
s
 
t
h
e
 
c
a
m
e
r
a
 
(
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
'
s
e
d
g
e
s
,
 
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
 
o
v
e
r
 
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
 
a
 
p
r
e
s
s
 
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
)
,
 
z
o
o
m
,
 
T
a
b
 
a
n
d
E
s
c
a
p
e
,
 
a
n
d
 
i
t
 
h
a
s
 
n
o
 
c
h
a
t
.
 
E
s
c
a
p
e
 
l
e
a
v
e
s
 
a
t
 
o
n
c
e
;
 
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
 
t
r
a
n
s
p
o
r
t
'
s
 
r
e
l
a
y
L
e
a
v
e
 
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
e
r
'
s
 
s
e
s
s
i
o
n
.
 
D
e
f
e
a
t
 
o
r
 
d
e
p
a
r
t
u
r
e
 
o
f
 
t
h
e
 
f
o
l
l
o
w
e
d
 
p
l
a
y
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
 
w
a
t
c
h
 
a
c
t
i
v
e
.
 
T
h
e
 
s
h
a
r
e
d
 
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
 
r
e
s
u
l
t
 
l
e
a
d
s
 
t
o
 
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
 
l
o
b
b
y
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
 
p
l
a
y
e
r
'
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
 
r
e
l
a
y
 
s
t
r
e
a
m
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
 
r
e
s
u
l
t
,
 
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
 
l
o
b
b
y
 
w
i
t
h
 
t
h
e
 
m
a
t
c
h
-
e
n
d
e
d
 
l
i
n
e
.
T
h
e
 
l
o
b
b
y
 
r
e
n
e
w
s
 
a
 
w
a
t
c
h
e
r
'
s
 
r
e
l
a
y
 
p
a
s
s
 
a
s
 
i
t
 
d
o
e
s
 
a
 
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
r
e
n
e
w
_
w
a
t
c
h
`
)
.
A
 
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
 
r
o
o
m
 
w
a
t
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
 
w
a
y
,
 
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
 
g
a
m
e
'
s
 
l
o
b
b
y
:
 
t
h
e
 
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
 
l
o
b
b
y
 
g
r
a
n
t
s
a
 
w
a
t
c
h
 
t
i
c
k
e
t
 
o
n
c
e
 
t
h
e
 
m
a
t
c
h
 
p
l
a
y
s
 
a
n
d
 
h
a
n
d
s
 
t
h
e
 
g
a
m
e
 
t
h
e
 
s
p
a
w
n
.
i
n
i
 
o
f
 
t
h
e
 
m
a
t
c
h
'
s
 
s
o
u
r
c
e
 
0
w
i
t
h
 
t
h
a
t
 
t
i
c
k
e
t
 
i
n
 
`
[
R
e
l
a
y
]
`
 
(
[
e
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
#
w
a
t
c
h
i
n
g
)
)
.
 
I
t
s
 
w
o
r
l
d
 
s
t
a
n
d
s
 
i
n
s
o
u
r
c
e
 
0
'
s
 
s
e
a
t
,
 
b
u
t
 
t
h
e
 
g
a
m
e
 
s
t
a
r
t
s
 
o
n
 
t
h
e
 
o
b
s
e
r
v
e
r
'
s
 
s
i
d
e
b
a
r
 
w
i
t
h
 
t
h
e
 
w
h
o
l
e
 
m
a
p
 
(
T
a
b
 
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
p
l
a
y
e
r
s
 
a
s
 
a
 
l
o
b
b
y
 
w
a
t
c
h
e
r
'
s
 
d
o
e
s
)
,
 
h
e
a
r
s
 
n
o
 
H
o
u
s
e
'
s
 
v
e
r
d
i
c
t
 
t
h
e
r
e
,
 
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
 
a
 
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
n
c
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
 
d
e
c
i
d
e
d
,
 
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
r
e
a
m
 
f
r
o
m
 
i
t
s
 
f
i
r
s
t
 
f
r
a
m
e
,
 
a
n
d
 
r
e
n
e
w
s
 
i
t
s
 
t
i
c
k
e
t
 
b
y
 
p
o
l
l
i
n
g
 
t
h
e
 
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
 
m
a
t
c
h
 
s
e
r
v
i
c
e
 
w
i
t
h
 
i
t
s
 
w
a
t
c
h
 
t
o
k
e
n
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
e
r
v
i
c
e
 
a
n
s
w
e
r
s
 
w
i
t
h
 
`
w
a
t
c
h
_
r
e
n
e
w
e
d
`
 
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
 
e
l
s
e
;
 
i
t
 
s
e
n
d
s
 
t
h
a
t
 
s
e
r
v
i
c
e
 
n
o
 
c
o
m
m
a
n
d
.
 
A
w
a
t
c
h
e
r
 
w
h
o
s
e
 
c
o
n
n
e
c
t
i
o
n
s
 
h
o
l
d
 
e
v
e
r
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
h
e
 
m
a
t
c
h
,
 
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
l
l
 
b
u
t
 
i
t
s
 
o
w
n
 
s
e
a
t
,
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
 
f
i
r
s
t
 
s
o
u
r
c
e
 
f
r
o
m
 
n
o
 
s
e
a
t
 
(
`
s
e
q
u
e
n
c
e
d
:
:
w
a
t
c
h
e
d
_
s
o
u
r
c
e
`
)
.
 
T
h
e
 
r
e
l
a
y
 
t
a
k
e
s
 
u
p
 
t
o
 
2
5
6
w
a
t
c
h
e
r
s
 
a
 
m
a
t
c
h
 
(
1
,
0
2
4
 
i
n
 
a
l
l
)
 
a
n
d
 
a
 
d
e
l
a
y
 
o
f
 
u
p
 
t
o
 
2
4
 
h
o
u
r
s
;
 
a
 
w
a
t
c
h
e
r
 
h
e
l
d
 
b
a
c
k
 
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
3
0
0
 
s
e
c
o
n
d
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
 
m
a
t
c
h
'
s
 
r
e
c
o
r
d
s
 
s
t
a
y
 
m
i
s
s
e
s
 
t
h
e
 
e
n
d
.
 
A
 
g
a
m
e
 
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
 
t
h
i
s
 
r
e
f
u
s
e
s
 
a
w
a
t
c
h
 
t
i
c
k
e
t
 
i
n
 
`
[
R
e
l
a
y
]
`
 
a
s
 
a
n
 
i
n
v
a
l
i
d
 
g
r
a
n
t
,
 
a
n
d
 
a
 
r
e
l
a
y
 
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
 
w
a
t
c
h
e
r
,
 
s
o
t
h
e
 
l
a
u
n
c
h
 
f
a
i
l
s
 
w
i
t
h
 
i
t
s
 
r
e
a
s
o
n
;
 
p
l
a
y
e
r
s
 
a
r
e
 
n
o
t
 
a
f
f
e
c
t
e
d
.
O
l
d
e
r
 
v
e
r
s
i
o
n
s
 
a
n
d
 
r
o
l
l
b
a
c
k
s
:
 
a
 
g
a
m
e
 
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
 
w
a
t
c
h
i
n
g
 
n
e
v
e
r
 
a
s
k
s
 
f
o
r
 
t
h
e
 
l
i
s
t
,
 
i
t
s
r
o
o
m
s
 
s
e
n
d
 
n
o
 
`
w
a
t
c
h
i
n
g
`
,
 
a
n
d
 
t
h
e
i
r
 
m
a
t
c
h
e
s
 
a
r
e
 
n
e
v
e
r
 
w
a
t
c
h
a
b
l
e
.
 
A
 
w
a
t
c
h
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
m
a
t
c
h
e
s
 
o
f
 
i
t
s
 
o
w
n
 
v
e
r
s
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
 
g
a
m
e
 
r
e
f
u
s
e
s
 
a
 
s
t
a
r
t
 
w
h
o
s
e
 
v
e
r
s
i
o
n
 
o
r
 
r
u
l
e
s
 
d
i
g
e
s
t
d
i
f
f
e
r
s
 
(
C
o
u
l
d
 
n
o
t
 
s
t
a
r
t
 
w
a
t
c
h
i
n
g
 
t
h
i
s
 
m
a
t
c
h
)
.
 
A
 
l
o
b
b
y
 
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
 
w
a
t
c
h
i
n
g
,
 
o
r
 
r
o
l
l
e
d
b
a
c
k
 
t
o
 
i
t
,
 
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
 
l
i
s
t
 
w
i
t
h
 
4
0
4
,
 
w
h
i
c
h
 
t
h
e
 
g
a
m
e
 
t
a
k
e
s
 
a
s
 
n
o
 
m
a
t
c
h
e
s
 
a
n
d
 
a
s
 
a
 
l
o
b
b
y
t
h
a
t
 
t
a
k
e
s
 
n
o
 
`
w
a
t
c
h
i
n
g
`
:
 
a
 
r
o
o
m
'
s
 
o
p
t
i
o
n
s
 
t
h
e
n
 
l
e
a
v
e
 
i
t
 
o
u
t
.
 
B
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
s
t
'
s
 
f
i
r
s
t
a
n
s
w
e
r
 
a
 
r
o
o
m
 
s
e
n
d
s
 
i
t
,
 
a
n
d
 
a
n
 
o
l
d
 
l
o
b
b
y
 
r
e
f
u
s
e
s
 
t
h
o
s
e
 
o
p
t
i
o
n
s
:
 
t
h
e
 
h
o
s
t
'
s
 
g
a
m
e
 
s
t
o
p
s
s
e
n
d
i
n
g
 
i
t
,
 
s
a
y
s
 
s
o
,
 
a
n
d
 
t
h
e
 
r
o
o
m
 
p
l
a
y
s
 
u
n
w
a
t
c
h
e
d
.
 
A
 
l
o
b
b
y
 
t
h
a
t
 
l
i
s
t
s
 
m
a
t
c
h
e
s
 
r
e
f
u
s
e
d
s
o
m
e
t
h
i
n
g
 
e
l
s
e
,
 
s
o
 
t
h
e
 
r
o
o
m
 
k
e
e
p
s
 
i
t
s
 
W
a
t
c
h
i
n
g
 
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
 
a
s
k
s
 
f
o
r
 
t
h
e
 
l
i
s
t
 
a
g
a
i
n
;
 
a
4
0
4
 
t
h
e
n
,
 
a
f
t
e
r
 
a
 
r
o
l
l
b
a
c
k
,
 
s
t
o
p
s
 
t
h
e
 
r
o
o
m
'
s
 
W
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
 
s
a
m
e
 
w
a
y
.
 
A
 
g
r
a
n
t
 
t
h
a
t
 
c
o
m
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
 
p
l
a
y
e
r
 
g
a
v
e
 
u
p
 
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
s
 
h
a
n
d
e
d
 
b
a
c
k
 
(
`
u
n
w
a
t
c
h
`
)
.
 
A
 
r
e
l
a
y
 
r
o
l
l
e
d
 
b
a
c
k
t
o
 
b
e
f
o
r
e
 
w
a
t
c
h
e
r
s
 
r
e
f
u
s
e
s
 
w
a
t
c
h
 
t
i
c
k
e
t
s
:
 
a
 
n
e
w
 
w
a
t
c
h
e
n
d
s
 
i
n
 
t
h
e
 
l
o
b
b
y
 
w
i
t
h
 
t
h
e
 
r
e
l
a
y
 
c
o
n
n
e
c
t
i
o
n
 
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
 
a
 
w
a
t
c
h
e
r
 
a
l
r
e
a
d
y
 
o
n
 
i
t
 
l
o
s
e
s
i
t
s
 
c
o
n
n
e
c
t
i
o
n
 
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
 
t
o
 
t
h
e
 
l
o
b
b
y
 
w
i
t
h
 
t
h
e
 
u
s
u
a
l
 
m
e
s
s
a
g
e
.
A
 
g
a
m
e
 
t
h
a
t
 
d
o
e
s
 
n
o
t
 
s
e
n
d
 
`
V
e
r
a
-
W
a
t
c
h
-
A
I
:
 
1
`
,
 
s
u
c
h
 
a
s
 
a
n
y
 
r
e
l
e
a
s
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
i
s
,
 
g
e
t
s
n
o
 
m
a
r
k
e
d
 
c
e
r
t
i
f
i
c
a
t
e
,
 
p
l
a
y
s
 
o
n
e
 
p
e
r
s
o
n
'
s
 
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
 
t
h
e
 
r
e
l
a
y
 
a
s
 
b
e
f
o
r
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
s
e
e
s
 
a
 
m
a
t
c
h
 
w
h
e
r
e
 
o
n
l
y
 
A
I
 
p
l
a
y
 
l
i
s
t
e
d
.
 
A
 
l
o
b
b
y
 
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
 
t
h
i
s
 
m
a
r
k
s
 
n
o
 
c
e
r
t
i
f
i
c
a
t
e
,
s
o
 
o
n
e
 
p
e
r
s
o
n
 
w
a
t
c
h
i
n
g
 
A
I
 
p
l
a
y
 
p
l
a
y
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
 
r
e
l
a
y
,
 
u
n
w
a
t
c
h
e
d
,
 
a
n
d
 
i
t
 
l
i
s
t
s
 
n
o
 
s
u
c
h
m
a
t
c
h
.
 
A
 
l
o
b
b
y
 
r
o
l
l
e
d
 
b
a
c
k
 
t
o
 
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
 
w
i
l
l
 
n
o
t
 
s
i
g
n
 
a
 
m
a
r
k
e
d
 
m
a
t
c
h
'
s
 
c
e
r
t
i
f
i
c
a
t
e
a
g
a
i
n
,
 
s
o
 
t
h
a
t
 
m
a
t
c
h
'
s
 
r
e
l
a
y
 
t
i
c
k
e
t
 
e
v
e
n
t
u
a
l
l
y
 
e
x
p
i
r
e
s
.
 
E
n
a
b
l
e
 
`
o
r
d
e
r
e
d
_
a
l
o
n
e
`
o
n
l
y
 
a
f
t
e
r
 
u
p
g
r
a
d
i
n
g
 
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
 
r
e
l
a
y
.
 
B
e
f
o
r
e
 
a
 
r
o
l
l
b
a
c
k
,
 
r
e
m
o
v
e
 
t
h
e
 
f
i
e
l
d
 
f
r
o
m
t
h
e
 
f
l
e
e
t
 
c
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
 
t
o
 
k
e
e
p
 
n
e
w
 
s
o
l
o
 
m
a
t
c
h
e
s
 
l
o
c
a
l
.
 
W
a
i
t
 
f
o
r
 
e
x
i
s
t
i
n
g
 
m
a
r
k
e
d
m
a
t
c
h
e
s
 
t
o
 
e
n
d
 
b
e
f
o
r
e
 
r
o
l
l
i
n
g
 
b
a
c
k
 
t
h
e
 
l
o
b
b
y
 
o
r
 
r
e
l
a
y
.
#
#
#
 
R
e
t
u
r
n
i
n
g
 
a
f
t
e
r
 
a
 
m
a
t
c
h
T
h
e
 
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
 
o
w
n
s
 
i
t
s
 
r
e
t
u
r
n
 
t
o
 
a
 
k
e
p
t
 
L
A
N
/
W
O
L
 
r
o
o
m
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
 
t
h
e
g
u
e
s
t
'
s
 
L
A
N
 
r
e
j
o
i
n
 
d
e
a
d
l
i
n
e
 
a
n
d
 
t
h
e
 
s
t
o
c
k
 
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
 
s
t
a
g
e
 
c
h
o
s
e
n
 
b
y
C
o
n
t
i
n
u
e
.
 
T
h
e
 
l
o
b
b
y
 
d
i
s
p
l
a
y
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
 
d
i
s
p
o
s
i
t
i
o
n
 
a
n
d
 
s
e
n
d
s
 
t
h
e
 
e
m
i
t
t
e
d
j
o
i
n
 
o
r
 
f
i
n
i
s
h
 
r
e
q
u
e
s
t
s
.
 
A
 
s
t
o
c
k
 
L
A
N
 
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
 
o
r
 
r
e
t
r
y
u
s
e
s
 
B
C
6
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
 
B
e
g
i
n
,
 
O
p
t
i
o
n
s
,
 
A
c
k
 
a
n
d
 
G
o
 
p
a
c
k
e
t
s
.
 
O
n
l
y
 
p
l
a
y
i
n
g
c
o
n
n
e
c
t
i
o
n
s
 
v
o
t
e
 
o
r
 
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
.
 
T
h
e
 
h
o
s
t
 
s
e
n
d
s
 
O
p
t
i
o
n
s
 
a
f
t
e
r
 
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
s
s
i
g
n
m
e
n
t
s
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
s
 
a
f
t
e
r
 
o
n
e
 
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
m
e
n
t
f
r
o
m
 
e
a
c
h
 
r
e
q
u
i
r
e
d
 
g
u
e
s
t
.
 
A
 
h
a
n
d
o
f
f
 
t
h
a
t
 
t
i
m
e
s
 
o
u
t
 
s
e
n
d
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
 
s
c
o
p
e
d
D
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
 
a
 
p
e
e
r
 
a
l
r
e
a
d
y
 
l
o
a
d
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
l
e
a
s
e
s
 
i
t
s
 
l
o
a
d
e
r
.
I
f
 
t
h
e
 
d
e
p
a
r
t
u
r
e
 
i
s
 
l
o
s
t
,
 
t
h
e
 
n
e
x
t
 
m
i
s
s
i
o
n
'
s
 
l
o
a
d
i
n
g
 
d
e
a
d
l
i
n
e
 
s
t
i
l
l
 
r
e
t
i
r
e
s
t
h
e
 
e
n
t
i
r
e
 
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
 
w
h
e
n
 
a
 
r
e
q
u
i
r
e
d
 
p
l
a
y
i
n
g
 
c
o
n
n
e
c
t
i
o
n
 
i
s
 
m
i
s
s
i
n
g
.
A
 
r
o
l
l
b
a
c
k
 
r
e
s
t
o
r
e
s
 
t
h
a
t
 
b
u
i
l
d
'
s
 
r
e
t
u
r
n
 
h
a
n
d
l
i
n
g
.
 
M
i
x
e
d
 
b
u
i
l
d
s
 
a
r
e
 
r
e
f
u
s
e
d
b
y
 
t
h
e
 
r
o
o
m
 
a
g
r
e
e
m
e
n
t
 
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
 
s
i
d
e
 
c
a
n
 
e
n
t
e
r
 
a
 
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
.
#
#
#
 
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
 
C
a
m
p
a
i
g
n
 
r
o
o
m
s
C
h
o
o
s
e
 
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
 
s
e
r
i
e
s
 
a
n
d
 
s
t
a
g
e
 
i
n
 
t
h
e
 
r
o
o
m
’
s
 
m
o
d
e
 
a
n
d
 
m
a
p
 
c
o
n
t
r
o
l
s
.
 
T
h
e
h
o
s
t
 
s
e
t
s
 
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
 
a
n
d
 
a
s
s
i
g
n
s
 
a
 
d
i
s
t
i
n
c
t
 
r
o
l
e
 
t
o
 
e
v
e
r
y
 
p
l
a
y
i
n
g
c
o
n
n
e
c
t
i
o
n
.
 
C
l
i
e
n
t
s
 
c
h
e
c
k
 
t
h
e
 
s
t
a
g
e
’
s
 
m
i
n
i
m
u
m
 
a
n
d
 
e
f
f
e
c
t
i
v
e
 
m
a
x
i
m
u
m
 
p
l
a
y
e
r
c
o
u
n
t
s
,
 
t
h
e
n
 
c
o
m
p
i
l
e
 
t
h
e
 
s
a
m
e
 
H
o
u
s
e
 
b
i
n
d
i
n
g
s
,
 
r
u
l
e
 
p
o
l
i
c
y
 
a
n
d
 
c
o
n
t
r
o
l
 
g
r
a
n
t
s
.
T
h
e
 
e
f
f
e
c
t
i
v
e
 
m
a
x
i
m
u
m
 
a
l
s
o
 
r
e
s
p
e
c
t
s
 
t
h
e
 
n
u
m
b
e
r
 
o
f
 
r
o
l
e
s
 
a
n
d
 
t
h
e
 
r
o
o
m
c
a
p
a
c
i
t
y
.
 
W
i
t
h
 
n
o
 
r
o
l
e
s
,
 
t
h
e
 
m
a
p
’
s
 
`
[
B
a
s
i
c
]
 
P
l
a
y
e
r
`
 
s
u
p
p
l
i
e
s
 
o
n
e
 
p
l
a
y
i
n
g
 
H
o
u
s
e
.
T
h
e
 
g
a
m
e
 
n
u
m
b
e
r
s
 
p
l
a
y
i
n
g
 
s
o
u
r
c
e
s
 
i
n
 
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
l
a
y
e
r
-
n
a
m
e
 
o
r
d
e
r
.
 
R
o
l
e
s
 
t
h
a
t
s
h
a
r
e
 
a
 
H
o
u
s
e
 
k
e
e
p
 
s
e
p
a
r
a
t
e
 
s
o
u
r
c
e
 
n
u
m
b
e
r
s
 
a
n
d
 
g
r
a
n
t
s
.
 
A
 
w
a
t
c
h
e
r
 
h
a
s
 
n
o
 
r
o
l
e
a
n
d
 
d
o
e
s
 
n
o
t
 
o
c
c
u
p
y
 
a
 
H
o
u
s
e
.
 
[
C
a
m
p
a
i
g
n
 
a
u
t
h
o
r
i
n
g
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
 
s
e
t
u
p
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
#
#
#
#
 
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
 
a
d
m
i
s
s
i
o
n
L
A
N
 
s
e
n
d
s
 
`
E
x
t
e
n
d
e
d
O
p
t
i
o
n
s
 
{
 
a
g
r
e
e
m
e
n
t
,
 
c
u
r
r
e
n
t
_
s
p
e
e
d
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
 
a
d
m
i
s
s
i
o
n
s
,
 
b
o
d
y
 
}
`
u
n
d
e
r
 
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
 
r
o
o
m
 
s
c
o
p
e
,
 
`
S
e
s
s
i
o
n
S
c
o
p
e
 
{
 
e
p
o
c
h
,
 
r
e
v
i
s
i
o
n
 
}
`
.
 
T
h
e
 
g
u
e
s
t
c
h
e
c
k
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
 
`
a
g
r
e
e
m
e
n
t
`
 
b
e
f
o
r
e
 
i
t
 
d
e
c
o
d
e
s
 
t
h
e
 
t
a
g
g
e
d
 
b
o
d
y
.
 
T
h
e
 
a
c
c
e
p
t
e
d
b
o
d
y
 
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
 
o
l
d
e
r
 
o
p
t
i
o
n
s
 
f
o
r
 
t
h
a
t
 
s
c
o
p
e
.
|
 
F
i
e
l
d
 
|
 
M
e
a
n
i
n
g
 
|
|
 
-
-
-
 
|
 
-
-
-
 
|
|
 
`
c
u
r
r
e
n
t
_
s
p
e
e
d
`
 
|
 
V
a
l
u
e
 
a
l
r
e
a
d
y
 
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
 
h
o
s
t
.
 
T
h
e
 
g
u
e
s
t
 
a
p
p
l
i
e
s
 
i
t
 
w
h
e
n
 
a
c
c
e
p
t
i
n
g
 
t
h
e
 
o
p
t
i
o
n
s
.
 
|
|
 
`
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
`
 
|
 
S
e
t
u
p
 
t
r
a
c
k
b
a
r
 
v
a
l
u
e
.
 
T
h
e
 
m
a
t
c
h
 
t
a
k
e
s
 
t
h
i
s
 
v
a
l
u
e
 
a
t
 
l
a
u
n
c
h
.
 
|
|
 
`
a
d
m
i
s
s
i
o
n
s
`
 
|
 
E
x
i
s
t
i
n
g
 
L
A
N
 
p
e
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
 
|
|
 
`
b
o
d
y
.
k
i
n
d
=
"
s
t
o
c
k
"
`
 
|
 
S
t
o
c
k
 
`
r
o
o
m
`
 
a
n
d
 
o
p
t
i
o
n
a
l
 
`
r
a
n
d
o
m
_
m
a
p
`
 
r
e
c
o
r
d
.
 
|
|
 
`
b
o
d
y
.
k
i
n
d
=
"
c
a
m
p
a
i
g
n
"
`
 
|
 
A
u
t
h
o
r
e
d
 
`
r
o
o
m
`
 
a
n
d
 
h
o
s
t
 
`
s
e
e
d
`
.
 
|
T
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
 
r
o
o
m
 
c
a
r
r
i
e
s
 
`
s
e
r
i
e
s
`
,
 
`
s
t
a
g
e
`
,
 
`
m
a
n
i
f
e
s
t
_
s
h
a
2
5
6
`
,
 
`
m
a
p
_
s
h
a
2
5
6
`
,
`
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
m
a
p
_
d
i
g
e
s
t
`
,
 
`
a
t
t
e
m
p
t
`
,
 
`
p
l
a
y
e
r
_
l
i
m
i
t
`
,
 
`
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
`
,
`
p
l
a
y
i
n
g
_
s
o
u
r
c
e
s
`
 
a
n
d
 
`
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
`
.
 
A
 
p
l
a
y
i
n
g
 
r
o
w
 
c
o
n
t
a
i
n
s
 
`
p
l
a
y
e
r
`
 
a
n
d
 
`
r
o
l
e
`
.
P
l
a
y
e
r
s
 
a
n
d
 
w
a
t
c
h
e
r
s
 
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
 
f
r
o
m
 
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
o
n
t
e
n
t
.
 
T
h
e
 
m
a
n
i
f
e
s
t
 
d
i
g
e
s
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
 
e
x
a
c
t
 
`
c
a
m
p
a
i
g
n
.
i
n
i
`
 
b
y
t
e
s
,
 
t
h
e
 
m
a
p
 
d
i
g
e
s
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
 
e
x
a
c
t
 
m
a
p
f
i
l
e
,
 
a
n
d
 
t
h
e
 
e
f
f
e
c
t
i
v
e
 
m
a
p
 
d
i
g
e
s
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
 
p
a
r
s
e
d
 
m
a
p
 
a
f
t
e
r
 
I
N
I
 
i
n
c
l
u
d
e
s
.
T
h
e
 
l
a
u
n
c
h
e
r
 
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
o
s
e
 
p
r
o
o
f
s
 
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
t
t
i
n
g
 
t
h
e
 
s
t
a
r
t
.
O
n
l
i
n
e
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
 
r
o
o
m
 
n
e
e
d
s
 
a
 
l
o
b
b
y
 
t
h
a
t
 
o
f
f
e
r
s
 
`
c
a
m
p
a
i
g
n
_
r
o
o
m
s
`
 
(
H
o
s
t
O
p
t
i
o
n
s
`
c
a
m
p
a
i
g
n
`
 
i
n
 
[
t
h
e
 
l
o
b
b
y
 
p
r
o
t
o
c
o
l
]
(
l
o
b
b
y
-
p
r
o
t
o
c
o
l
.
m
d
)
)
.
 
V
E
R
A
'
s
 
l
o
b
b
y
 
d
o
e
s
 
n
o
t
,
 
s
o
 
t
h
e
g
a
m
e
 
s
a
y
s
 
t
h
e
r
e
 
t
h
a
t
 
o
n
l
i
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
 
r
o
o
m
s
 
a
r
e
 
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
.
 
L
A
N
 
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
 
i
n
s
t
a
l
l
e
d
 
s
e
r
i
e
s
 
a
n
d
 
m
a
t
c
h
i
n
g
 
b
u
i
l
d
s
.
#
#
#
#
 
C
u
t
s
c
e
n
e
s
 
a
n
d
 
s
t
a
g
e
 
c
h
a
n
g
e
s
C
a
m
p
a
i
g
n
 
c
o
n
t
r
o
l
s
 
s
h
a
r
e
 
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
 
g
l
o
b
a
l
 
c
h
a
n
n
e
l
.
 
E
a
c
h
 
r
e
c
o
r
d
c
a
r
r
i
e
s
 
a
 
s
t
a
g
e
 
a
t
t
e
m
p
t
 
a
n
d
 
e
i
t
h
e
r
 
t
h
e
 
L
A
N
 
r
o
o
m
 
s
c
o
p
e
 
o
r
 
t
h
e
 
a
u
t
h
e
n
t
i
c
a
t
e
d
 
W
O
L
m
a
t
c
h
 
i
d
e
n
t
i
t
y
.
 
S
t
a
g
e
 
a
n
d
 
n
a
r
r
a
t
i
v
e
 
a
b
o
r
t
s
 
a
r
e
 
s
e
n
t
 
d
i
r
e
c
t
l
y
 
o
v
e
r
 
t
h
a
t
 
r
o
u
t
e
b
e
f
o
r
e
 
t
e
a
r
d
o
w
n
.
 
T
h
e
s
e
 
f
i
n
a
l
 
U
D
P
 
n
o
t
i
f
i
c
a
t
i
o
n
s
 
a
r
e
 
b
e
s
t
 
e
f
f
o
r
t
.
 
A
 
s
t
a
g
e
a
b
o
r
t
 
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
s
 
d
u
r
i
n
g
 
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
.
 
N
a
r
r
a
t
i
v
e
r
e
a
d
i
n
e
s
s
 
a
l
s
o
 
c
a
r
r
i
e
s
 
t
h
e
 
b
o
u
n
d
a
r
y
 
o
r
d
i
n
a
l
 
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
 
t
i
c
k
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
 
t
h
e
 
h
o
l
d
 
w
h
e
n
 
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
 
s
o
u
r
c
e
s
 
h
a
v
e
r
e
p
o
r
t
e
d
 
r
e
a
d
i
n
e
s
s
 
f
o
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
 
r
e
s
u
l
t
i
n
g
s
c
e
n
a
r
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
n
p
u
t
s
 
a
t
 
t
h
e
 
s
a
m
e
 
p
o
i
n
t
 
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
 
r
e
p
l
a
y
.
 
P
l
a
y
i
n
g
c
l
i
e
n
t
s
 
e
x
c
l
u
d
e
 
t
h
e
 
h
o
l
d
 
f
r
o
m
 
l
a
g
 
r
e
p
o
r
t
i
n
g
.
 
O
n
 
a
n
 
o
r
d
e
r
e
d
 
W
O
L
 
m
a
t
c
h
 
t
h
a
t
s
u
p
p
o
r
t
s
 
s
h
a
r
e
d
 
p
a
u
s
e
,
 
t
h
e
 
h
o
s
t
 
r
e
q
u
e
s
t
s
 
a
 
r
e
l
a
y
 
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
s
 
t
h
e
 
c
l
o
c
k
a
f
t
e
r
 
a
l
l
 
p
l
a
y
i
n
g
 
p
e
e
r
s
 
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
 
t
h
e
 
r
e
l
e
a
s
e
.
 
T
h
e
 
h
o
s
t
 
l
e
a
v
e
s
 
a
n
 
e
x
i
s
t
i
n
g
p
l
a
y
e
r
 
p
a
u
s
e
 
i
n
 
p
l
a
c
e
.
 
T
h
e
 
r
e
l
a
y
 
s
t
o
p
s
 
s
e
a
l
i
n
g
 
a
t
 
i
t
s
 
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
n
d
 
c
o
n
t
i
n
u
e
s
 
f
r
o
m
 
t
h
e
r
e
 
w
i
t
h
o
u
t
 
c
o
u
n
t
i
n
g
 
t
h
e
 
s
t
o
p
p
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
.
 
A
 
c
o
n
n
e
c
t
i
o
n
w
a
t
c
h
e
r
 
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
s
 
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
 
s
e
r
v
i
c
e
s
 
l
o
c
a
l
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
 
p
l
a
y
i
n
g
 
t
h
e
 
c
l
i
p
s
o
r
 
s
e
n
d
i
n
g
 
r
e
a
d
i
n
e
s
s
,
 
a
n
d
 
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
 
r
e
l
a
y
'
s
 
s
e
a
l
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
.
 
F
r
a
m
e
s
 
a
l
r
e
a
d
y
s
e
a
l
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
 
p
a
u
s
e
 
r
e
m
a
i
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
 
t
o
 
w
a
t
c
h
e
r
s
.
 
I
f
 
t
h
e
 
r
e
l
a
y
 
c
a
n
n
o
t
p
a
u
s
e
 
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
,
 
i
n
 
a
 
f
e
d
e
r
a
t
e
d
 
m
a
t
c
h
 
o
r
 
d
u
r
i
n
g
 
i
t
s
 
p
a
u
s
e
 
c
o
o
l
d
o
w
n
)
,
 
t
h
e
f
r
o
n
t
i
e
r
 
c
a
n
 
a
d
v
a
n
c
e
 
w
h
i
l
e
 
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
 
a
r
e
 
h
e
l
d
.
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
:
:
N
e
t
w
o
r
k
P
h
a
s
e
`
 
o
w
n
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
 
v
o
t
e
 
a
n
d
 
s
t
a
g
e
 
h
a
n
d
o
f
f
.
 
*
*
R
e
t
r
y
*
*
r
e
u
s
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
 
s
t
a
g
e
’
s
 
e
n
t
r
y
 
r
e
c
o
r
d
.
 
A
 
r
o
u
t
e
 
u
s
e
s
 
t
h
e
 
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
 
c
a
p
t
u
r
e
d
a
t
 
t
h
e
 
e
n
d
 
o
f
 
t
h
e
 
o
u
t
g
o
i
n
g
 
s
t
a
g
e
.
 
T
h
e
 
h
o
s
t
 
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
 
n
e
x
t
 
r
e
c
i
p
e
 
a
f
t
e
r
 
a
l
l
p
l
a
y
i
n
g
 
s
o
u
r
c
e
s
 
v
o
t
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
 
o
p
t
i
o
n
.
 
I
t
s
 
p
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
 
i
n
c
l
u
d
e
s
 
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
 
s
t
a
t
e
 
h
a
s
h
 
a
n
d
 
t
h
e
 
S
H
A
-
2
5
6
 
o
f
 
t
h
e
 
n
e
x
t
 
r
o
o
m
 
r
e
c
i
p
e
.
 
G
u
e
s
t
s
 
v
e
r
i
f
y
 
t
h
e
r
e
c
i
p
e
 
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
 
i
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
 
h
o
s
t
 
s
e
n
d
s
 
B
e
g
i
n
.
 
T
h
e
 
h
o
s
t
 
c
o
l
l
e
c
t
s
 
t
h
e
B
e
g
i
n
 
r
e
c
e
i
p
t
s
 
b
e
f
o
r
e
 
r
e
t
i
r
i
n
g
 
t
h
e
 
o
l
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
.
 
L
A
N
 
k
e
e
p
s
 
t
h
e
 
s
o
c
k
e
t
,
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
 
t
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
 
r
e
v
i
s
i
o
n
 
a
n
d
 
r
e
s
e
t
s
 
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
.
 
D
u
r
i
n
g
p
r
o
m
o
t
i
o
n
 
i
t
 
c
a
n
 
r
e
-
a
c
k
 
a
n
 
e
x
a
c
t
 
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
 
f
i
n
a
l
 
r
e
c
e
i
p
t
 
f
r
o
m
 
t
h
e
 
o
l
d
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
l
d
 
g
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
 
l
o
a
d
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
s
 
s
t
a
y
 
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
 
s
u
c
c
e
s
s
o
r
’
s
q
u
e
u
e
s
.
 
O
n
 
W
O
L
 
t
h
e
 
h
o
s
t
 
k
e
e
p
s
 
t
h
e
 
o
l
d
 
r
e
l
a
y
 
a
c
t
i
v
e
 
f
o
r
 
t
h
e
 
n
e
g
o
t
i
a
t
e
d
 
r
e
t
r
y
i
n
t
e
r
v
a
l
s
 
s
o
 
i
t
 
c
a
n
 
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
 
r
e
t
r
i
e
s
 
o
f
 
t
h
e
 
l
a
s
t
 
B
e
g
i
n
 
r
e
c
e
i
p
t
s
.
 
A
 
g
u
e
s
t
t
h
a
t
 
r
e
c
e
i
v
e
s
 
B
e
g
i
n
 
l
a
t
e
 
s
t
i
l
l
 
h
a
s
 
t
i
m
e
 
t
o
 
s
e
n
d
 
a
n
d
 
r
e
t
r
y
 
i
t
s
 
r
e
c
e
i
p
t
.
 
T
h
e
r
e
o
p
e
n
e
d
 
r
o
o
m
 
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
 
c
h
o
s
e
n
s
t
a
g
e
 
a
n
d
 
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
.
 
I
t
 
a
u
t
o
-
s
t
a
r
t
s
 
o
n
l
y
 
i
f
 
i
t
s
 
p
l
a
y
i
n
g
 
r
o
s
t
e
r
 
s
t
i
l
l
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
 
v
o
t
e
d
 
r
o
s
t
e
r
.
 
A
 
L
A
N
 
s
u
c
c
e
s
s
o
r
 
u
s
e
s
 
t
h
e
 
c
o
n
n
e
c
t
e
d
 
p
l
a
y
i
n
g
 
s
o
u
r
c
e
s
a
n
d
 
m
u
s
t
 
m
e
e
t
 
t
h
e
 
t
a
r
g
e
t
 
s
t
a
g
e
’
s
 
p
l
a
y
e
r
 
l
i
m
i
t
s
.
 
D
e
p
a
r
t
u
r
e
 
d
u
r
i
n
g
 
t
h
e
 
v
o
t
e
 
o
r
a
n
 
e
x
p
i
r
e
d
 
h
a
n
d
o
f
f
 
a
b
o
r
t
s
 
i
t
.
 
W
a
t
c
h
e
r
 
d
e
p
a
r
t
u
r
e
 
l
e
a
v
e
s
 
t
h
e
 
q
u
o
r
u
m
 
a
l
o
n
e
.
#
#
#
#
 
R
e
l
e
a
s
e
s
 
a
n
d
 
r
o
l
l
b
a
c
k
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
 
b
u
i
l
d
 
a
g
r
e
e
m
e
n
t
 
r
e
f
u
s
e
s
 
m
i
x
e
d
 
b
u
i
l
d
s
 
b
e
f
o
r
e
 
s
t
a
r
t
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
 
w
h
e
n
t
h
e
 
n
e
w
e
r
 
b
u
i
l
d
 
u
s
e
s
 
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
 
o
p
t
i
o
n
s
 
b
o
d
y
.
 
A
n
 
o
l
d
e
r
 
g
a
m
e
 
u
s
e
s
 
t
h
e
 
s
t
o
c
k
r
o
o
m
 
p
a
t
h
.
 
R
o
l
l
i
n
g
 
b
a
c
k
 
t
h
e
 
l
o
b
b
y
 
r
e
m
o
v
e
s
 
o
n
l
i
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
 
c
r
e
a
t
i
o
n
 
i
f
 
t
h
e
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
 
s
t
o
p
s
 
a
d
v
e
r
t
i
s
i
n
g
 
`
c
a
m
p
a
i
g
n
_
r
o
o
m
s
`
.
 
F
o
r
 
a
 
r
e
l
e
a
s
e
d
 
l
o
b
b
y
 
t
h
a
t
d
o
e
s
 
n
o
t
 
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
 
c
a
m
p
a
i
g
n
 
r
e
c
o
r
d
 
t
h
r
o
u
g
h
 
s
t
a
r
t
 
a
n
d
 
w
a
t
c
h
i
n
g
,
 
h
o
s
t
 
o
n
L
A
N
.
#
#
 
N
a
t
i
v
e
 
b
e
h
a
v
i
o
r
 
a
n
d
 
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
 
b
o
u
n
d
s
T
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
 
n
a
t
i
v
e
 
s
c
h
e
d
u
l
i
n
g
/
r
e
l
i
a
b
i
l
i
t
y
 
d
e
t
a
i
l
s
 
a
p
p
l
y
 
t
o
 
L
A
N
 
a
n
d
 
t
o
 
t
h
e
 
n
a
t
i
v
e
r
e
l
i
a
b
l
e
 
m
e
s
s
a
g
e
s
 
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
 
s
e
n
d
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
 
r
e
l
a
y
 
a
s
 
D
A
T
A
;
 
t
h
e
 
r
e
l
a
y
-
o
r
d
e
r
e
d
c
o
m
m
a
n
d
 
s
t
r
e
a
m
 
a
b
o
v
e
 
i
s
 
a
n
 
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
 
a
d
a
p
t
a
t
i
o
n
.
-
 
E
v
e
n
t
 
p
a
c
k
e
t
s
 
u
s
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
 
l
a
y
o
u
t
s
 
a
n
d
 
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
 
c
o
m
p
r
e
s
s
i
o
n
 
c
a
c
h
e
s
 
f
r
o
m
 
 
`
6
4
B
4
D
0
`
,
 
`
6
4
B
6
6
0
`
 
a
n
d
 
`
6
4
B
D
D
0
`
.
 
T
h
e
 
p
a
c
k
e
t
 
b
o
u
n
d
a
r
y
 
r
e
j
e
c
t
s
 
a
 
s
e
m
a
n
t
i
c
 
e
v
e
n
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
u
p
p
o
r
t
e
d
 
r
a
w
 
c
o
m
m
a
n
d
 
p
r
o
d
u
c
e
r
 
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
 
i
n
v
e
n
t
i
n
g
 
a
 
w
i
r
e
 
f
o
r
m
.
 
 
O
n
 
L
A
N
 
e
v
e
r
y
 
p
a
c
k
e
t
,
 
F
R
A
M
E
S
Y
N
C
 
p
r
o
b
e
s
 
i
n
c
l
u
d
e
d
,
 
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
 
V
E
R
A
'
s
 
`
V
C
M
\
x
0
1
`
 
 
a
n
d
 
a
 
l
i
t
t
l
e
-
e
n
d
i
a
n
 
u
6
4
 
c
o
m
m
a
n
d
 
f
r
o
n
t
i
e
r
 
w
i
t
h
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
 
5
5
8
 
b
y
t
e
s
,
 
a
n
d
 
a
 
 
r
e
c
e
i
v
e
r
 
r
e
f
u
s
e
s
 
o
n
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
 
(
`
n
e
t
:
:
e
v
e
n
t
_
p
a
c
k
e
t
`
)
.
 
V
E
R
A
'
s
 
o
w
n
 
r
e
c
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
 
L
A
N
 
p
a
c
k
e
t
s
 
a
n
d
 
o
n
l
i
n
e
 
b
a
t
c
h
e
s
 
c
a
r
r
y
 
a
l
i
k
e
,
 
a
r
e
 
l
a
i
d
 
o
u
t
 
i
n
 
 
`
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
`
:
 
0
x
3
0
 
p
a
i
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
 
0
x
3
1
 
b
u
n
k
e
r
 
e
j
e
c
t
 
(
s
t
i
l
l
 
d
e
c
o
d
e
d
 
s
o
 
o
l
d
e
r
 
 
r
e
c
o
r
d
i
n
g
s
 
p
l
a
y
;
 
n
o
 
i
n
p
u
t
 
s
e
n
d
s
 
i
t
)
,
 
0
x
3
2
 
p
r
o
d
u
c
e
r
 
c
y
c
l
e
,
 
a
n
d
 
0
x
3
3
 
e
x
p
l
i
c
i
t
 
 
t
a
r
g
e
t
-
H
o
u
s
e
 
e
c
o
n
o
m
i
c
 
o
r
d
e
r
.
 
T
h
e
 
0
x
3
3
 
b
o
d
y
 
i
s
 
a
 
n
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
 
s
l
o
t
 
b
y
t
e
,
 
a
n
 
 
i
n
n
e
r
 
e
c
o
n
o
m
i
c
 
o
p
c
o
d
e
 
b
y
t
e
,
 
a
n
d
 
2
1
 
b
y
t
e
s
 
o
f
 
i
n
n
e
r
 
p
a
y
l
o
a
d
 
w
i
t
h
 
z
e
r
o
 
p
a
d
d
i
n
g
.
 
 
T
h
e
 
e
v
e
n
t
 
h
e
a
d
e
r
 
s
t
i
l
l
 
a
u
t
h
e
n
t
i
c
a
t
e
s
 
t
h
e
 
i
s
s
u
i
n
g
 
s
o
u
r
c
e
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
 
 
r
e
q
u
i
r
e
s
 
F
u
l
l
C
o
n
t
r
o
l
 
o
v
e
r
 
t
h
e
 
t
a
r
g
e
t
.
 
O
r
d
i
n
a
r
y
 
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
 
a
n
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
 
r
e
c
o
r
d
s
 
c
o
n
t
i
n
u
e
 
t
o
 
u
s
e
 
t
h
e
 
s
o
u
r
c
e
'
s
 
p
r
i
m
a
r
y
 
H
o
u
s
e
.
 
T
h
e
 
b
u
i
l
d
 
 
c
h
e
c
k
 
r
e
f
u
s
e
s
 
p
e
e
r
s
 
w
i
t
h
 
o
l
d
e
r
 
c
o
d
e
c
s
 
b
e
f
o
r
e
 
p
l
a
y
.
-
 
`
6
4
9
C
A
0
`
 
m
i
r
r
o
r
s
 
t
h
e
 
l
o
c
a
l
 
O
u
t
L
i
s
t
 
b
e
f
o
r
e
 
b
r
o
a
d
c
a
s
t
i
n
g
 
i
t
.
 
S
e
n
d
 
f
a
i
l
u
r
e
s
 
d
o
 
n
o
t
 
 
u
n
d
o
 
t
h
a
t
 
m
i
r
r
o
r
;
 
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
 
n
a
t
i
v
e
 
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
v
e
r
y
 
p
a
t
h
s
 
d
e
c
i
d
e
 
w
h
a
t
 
 
h
a
p
p
e
n
s
 
n
e
x
t
.
 
T
r
a
n
s
p
o
r
t
 
q
u
e
u
e
s
 
r
e
t
a
i
n
 
b
y
t
e
s
,
 
n
o
t
 
g
a
m
e
p
l
a
y
 
d
e
c
i
s
i
o
n
s
.
-
 
P
r
i
v
a
t
e
 
a
n
d
 
g
l
o
b
a
l
 
c
o
n
n
e
c
t
i
o
n
s
 
s
h
a
r
e
 
t
h
e
 
`
4
8
C
3
E
0
`
 
s
e
n
d
/
r
e
t
r
y
 
o
w
n
e
r
.
 
G
l
o
b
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
 
a
n
d
 
F
I
F
O
 
r
e
t
i
r
e
m
e
n
t
 
p
r
e
s
e
r
v
e
 
`
5
3
F
C
B
0
`
,
 
`
5
3
F
F
1
0
`
 
a
n
d
 
`
5
4
0
0
D
0
`
 
b
e
h
a
v
i
o
r
.
-
 
O
r
d
i
n
a
r
y
 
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
s
 
u
s
e
 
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
 
s
o
c
k
e
t
 
e
v
e
n
 
a
f
t
e
r
 
a
n
 
a
l
t
e
r
n
a
t
e
-
s
o
c
k
e
t
 
 
r
e
c
e
i
v
e
.
 
T
h
e
 
n
a
t
i
v
e
 
e
x
c
e
p
t
i
o
n
 
i
s
 
t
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
 
C
D
E
F
 
r
o
u
t
e
r
 
c
o
n
n
e
c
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
 
i
s
 
 
n
o
t
 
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
 
h
e
r
e
.
-
 
R
a
w
 
U
D
P
 
s
e
n
d
 
a
t
t
e
m
p
t
s
 
f
o
l
l
o
w
 
`
7
B
2
3
B
0
`
/
`
7
B
3
A
A
0
`
:
 
h
a
r
d
 
e
r
r
o
r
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
 
e
x
a
c
t
 
F
I
F
O
 
 
h
e
a
d
;
 
W
o
u
l
d
B
l
o
c
k
 
r
e
t
i
r
e
s
 
t
h
a
t
 
r
a
w
 
a
t
t
e
m
p
t
.
 
T
h
e
 
r
e
l
i
a
b
l
e
 
o
w
n
e
r
 
s
t
i
l
l
 
c
o
n
t
r
o
l
s
 
i
t
s
 
 
r
e
t
r
y
.
 
P
o
r
t
a
b
l
e
 
p
o
l
l
i
n
g
 
s
u
p
p
l
i
e
s
 
w
r
i
t
e
 
o
p
p
o
r
t
u
n
i
t
i
e
s
 
i
n
 
p
l
a
c
e
 
o
f
 
W
i
n
3
2
 
e
v
e
n
t
s
.
-
 
L
A
N
 
p
r
e
/
p
o
s
t
-
G
O
 
t
i
m
i
n
g
 
p
r
e
s
e
r
v
e
s
 
t
h
e
 
d
i
s
t
i
n
c
t
 
h
o
s
t
 
a
n
d
 
g
u
e
s
t
 
p
a
t
h
s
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
 
 
c
o
n
d
i
t
i
o
n
a
l
 
p
r
i
m
a
r
y
-
g
l
o
b
a
l
 
r
e
s
p
o
n
s
e
-
t
i
m
e
 
r
e
a
d
s
 
a
n
d
 
s
i
g
n
e
d
 
v
e
r
s
u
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
 
G
u
e
s
t
 
G
O
 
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
 
g
i
v
e
s
 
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
 
g
l
o
b
a
l
 
c
h
a
n
n
e
l
 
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
 
 
t
i
m
i
n
g
.
 
A
f
t
e
r
 
g
a
m
e
p
l
a
y
 
p
e
e
r
s
 
a
r
e
 
i
n
s
t
a
l
l
e
d
,
 
`
5
2
E
A
1
8
`
/
`
5
2
E
A
4
F
`
 
s
e
l
e
c
t
 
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
r
i
v
a
t
e
 
a
n
d
 
p
r
i
m
a
r
y
-
g
l
o
b
a
l
 
r
e
t
r
y
 
i
n
t
e
r
v
a
l
s
.
-
 
T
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
u
c
c
e
s
s
f
u
l
 
p
l
a
y
e
r
 
b
a
r
r
i
e
r
 
r
e
s
e
t
s
 
r
e
s
p
o
n
s
e
 
h
i
s
t
o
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
 
 
s
h
a
r
e
d
 
`
4
8
B
A
A
0
`
 
o
w
n
e
r
.
 
T
h
i
s
 
p
r
e
s
e
r
v
e
s
 
p
e
n
d
i
n
g
 
t
r
a
f
f
i
c
,
 
o
r
i
g
i
n
a
l
 
s
e
n
d
 
t
i
m
e
s
t
a
m
p
s
,
 
 
s
e
q
u
e
n
c
e
 
c
o
u
n
t
e
r
s
 
a
n
d
 
r
e
c
e
i
v
e
 
h
i
s
t
o
r
y
.
 
W
O
L
'
s
 
p
e
r
i
o
d
i
c
 
r
e
s
e
t
 
s
c
h
e
d
u
l
i
n
g
 
a
n
d
 
i
t
s
 
 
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
 
c
h
a
n
n
e
l
s
 
r
e
m
a
i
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
 
c
u
r
r
e
n
t
 
L
A
N
 
p
a
t
h
.
-
 
O
r
d
i
n
a
r
y
 
w
a
i
t
s
 
u
s
e
 
t
h
e
 
p
r
i
v
a
t
e
 
r
e
s
p
o
n
s
e
 
m
a
x
i
m
u
m
 
f
r
o
m
 
`
5
4
2
4
5
0
`
;
 
p
r
i
m
a
r
y
-
g
l
o
b
a
l
 
 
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
 
h
i
s
t
o
r
y
 
i
s
 
e
x
c
l
u
d
e
d
.
 
T
h
e
 
n
a
t
i
v
e
 
o
p
t
i
o
n
a
l
 
e
x
t
r
a
 
c
h
a
n
n
e
l
 
a
t
 
 
m
a
n
a
g
e
r
 
`
+
5
0
`
 
r
e
m
a
i
n
s
 
a
n
 
u
n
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
 
d
e
p
e
n
d
e
n
c
y
.
-
 
T
h
e
 
L
A
N
 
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
 
m
e
s
s
a
g
e
'
s
 
n
a
m
e
 
f
i
e
l
d
 
h
o
l
d
s
 
1
9
 
b
y
t
e
s
 
a
n
d
 
a
 
t
e
r
m
i
n
a
t
o
r
.
 
A
n
 
 
o
n
l
i
n
e
 
n
a
m
e
 
m
a
y
 
b
e
 
2
4
 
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
,
 
s
o
 
V
E
R
A
 
w
r
i
t
e
s
 
t
h
e
 
f
i
r
s
t
 
1
9
 
b
y
t
e
s
 
o
f
 
a
 
l
o
n
g
e
r
 
 
n
a
m
e
 
a
n
d
 
r
e
c
e
i
v
e
r
s
 
m
a
t
c
h
 
a
 
s
e
n
d
e
r
 
b
y
 
t
h
a
t
 
s
a
m
e
 
p
r
e
f
i
x
 
(
t
o
g
e
t
h
e
r
 
w
i
t
h
 
i
t
s
 
 
e
n
d
p
o
i
n
t
,
 
a
s
 
b
e
f
o
r
e
)
.
 
L
A
N
 
n
a
m
e
s
 
a
r
e
 
a
t
 
m
o
s
t
 
1
9
 
a
n
d
 
t
r
a
v
e
l
 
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
 
m
a
t
c
h
 
c
h
a
t
 
l
i
n
e
 
f
r
o
m
 
a
n
 
e
n
d
p
o
i
n
t
 
i
n
 
t
h
e
 
r
o
s
t
e
r
 
s
h
o
w
s
 
u
n
d
e
r
 
t
h
e
 
n
a
m
e
 
a
n
d
 
 
c
o
l
o
u
r
 
t
h
e
 
r
o
o
m
 
a
d
m
i
t
t
e
d
 
f
o
r
 
i
t
,
 
s
o
 
a
 
l
o
n
g
e
r
 
o
n
l
i
n
e
 
n
a
m
e
 
a
r
r
i
v
e
s
 
w
h
o
l
e
.
 
O
n
 
a
 
 
r
e
l
a
y
 
m
a
t
c
h
,
 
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
s
 
t
h
e
 
r
e
l
a
y
 
a
u
t
h
e
n
t
i
c
a
t
e
s
,
 
n
o
 
p
l
a
y
e
r
 
c
a
n
 
s
p
e
a
k
 
a
s
 
 
a
n
o
t
h
e
r
.
 
O
n
 
L
A
N
 
o
r
 
a
 
d
i
r
e
c
t
 
s
p
a
w
n
 
a
 
s
e
n
d
e
r
 
a
t
 
a
n
 
e
n
d
p
o
i
n
t
 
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
 
r
o
s
t
e
r
 
 
(
a
 
r
e
b
o
u
n
d
 
a
d
d
r
e
s
s
,
 
o
r
 
a
 
s
e
c
o
n
d
 
s
o
c
k
e
t
)
 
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
 
t
h
e
 
p
a
c
k
e
t
'
s
 
o
w
n
.
 
 
A
 
L
A
N
 
n
a
m
e
 
i
s
 
t
h
e
 
s
a
v
e
d
 
p
l
a
y
e
r
 
n
a
m
e
'
s
 
b
y
t
e
s
:
 
g
a
m
e
m
d
 
c
o
p
i
e
s
 
t
h
e
m
 
i
n
t
o
 
e
a
c
h
 
p
a
c
k
e
t
 
 
(
`
5
D
C
6
A
6
`
)
 
a
n
d
 
s
h
o
w
s
 
t
h
e
m
 
o
n
e
 
b
y
t
e
 
t
o
 
a
 
c
h
a
r
a
c
t
e
r
 
(
`
7
3
5
1
2
0
`
)
,
 
s
o
 
e
v
e
r
y
 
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
 
s
e
n
d
e
r
 
t
o
o
,
 
s
e
e
s
 
t
h
e
 
s
a
m
e
 
n
a
m
e
,
 
a
n
d
 
a
 
n
a
m
e
 
b
e
y
o
n
d
 
A
S
C
I
I
 
s
h
o
w
s
 
a
s
 
i
t
s
 
b
y
t
e
s
.
 
 
T
h
e
 
p
a
c
k
e
t
 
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
 
O
l
d
e
r
 
b
u
i
l
d
s
 
o
n
 
W
i
n
d
o
w
s
 
s
e
n
t
 
o
t
h
e
r
 
b
y
t
e
s
 
f
o
r
 
s
u
c
h
 
a
 
 
n
a
m
e
 
t
h
a
n
 
t
h
e
y
 
u
s
e
d
 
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
,
 
s
o
 
a
 
g
a
m
e
 
t
h
e
y
 
h
o
s
t
e
d
 
c
o
u
l
d
 
n
o
t
 
b
e
 
j
o
i
n
e
d
;
 
 
d
i
f
f
e
r
e
n
t
 
b
u
i
l
d
s
 
m
e
e
t
 
o
n
l
y
 
i
n
 
t
h
e
 
l
o
b
b
y
,
 
w
h
e
r
e
 
s
u
c
h
 
a
 
n
a
m
e
 
n
o
w
 
l
o
o
k
s
 
d
i
f
f
e
r
e
n
t
.
-
 
A
 
p
l
a
y
e
r
'
s
 
c
o
l
o
u
r
 
t
r
a
v
e
l
s
 
a
s
 
t
h
e
 
n
u
m
b
e
r
 
t
h
e
 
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
 
i
t
 
u
n
d
e
r
:
 
0
 
t
o
 
7
 
f
o
r
 
 
g
a
m
e
m
d
'
s
 
e
i
g
h
t
,
 
8
 
f
o
r
 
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
 
a
n
d
 
9
 
t
o
 
3
0
 
f
o
r
 
V
E
R
A
'
s
 
 
[
e
x
t
r
a
 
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
.
 
T
h
e
 
L
A
N
 
f
i
e
l
d
s
 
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
 
s
l
o
t
 
 
a
l
r
e
a
d
y
 
c
a
r
r
i
e
d
 
t
h
a
t
 
r
a
n
g
e
,
 
s
o
 
n
o
 
p
a
c
k
e
t
 
c
h
a
n
g
e
d
,
 
a
n
d
 
a
 
r
o
o
m
 
k
e
e
p
s
 
e
a
c
h
 
c
o
l
o
u
r
 
t
o
 
 
o
n
e
 
p
l
a
y
e
r
 
w
h
i
l
e
 
i
t
 
l
i
s
t
s
 
a
t
 
l
e
a
s
t
 
a
s
 
m
a
n
y
 
c
o
l
o
u
r
s
 
a
s
 
i
t
 
h
a
s
 
p
l
a
y
e
r
s
.
-
 
L
A
N
 
c
h
a
t
 
i
n
 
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
 
s
e
t
u
p
 
r
o
o
m
s
 
c
a
r
r
i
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
 
f
i
x
e
d
 
c
h
a
t
 
c
o
l
o
u
r
,
 
 
`
0
x
0
0
0
0
F
0
F
0
`
 
(
`
5
D
E
3
6
0
`
)
,
 
n
o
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
'
s
 
c
o
l
o
u
r
 
n
u
m
b
e
r
;
 
m
a
t
c
h
 
c
h
a
t
 
c
a
r
r
i
e
s
 
t
h
e
 
 
n
u
m
b
e
r
,
 
a
n
d
 
c
o
-
o
p
'
s
 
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
 
t
h
e
 
f
i
x
e
d
 
c
o
l
o
u
r
.
 
D
i
f
f
e
r
e
n
t
 
b
u
i
l
d
s
 
m
e
e
t
 
o
n
l
y
 
i
n
 
 
t
h
e
 
l
o
b
b
y
,
 
w
h
e
r
e
 
o
l
d
e
r
 
o
n
e
s
 
a
l
r
e
a
d
y
 
s
e
n
t
 
t
h
e
 
f
i
x
e
d
 
c
o
l
o
u
r
;
 
t
h
e
y
 
s
h
o
w
 
o
t
h
e
r
s
'
 
 
l
i
n
e
s
 
a
s
 
`
n
a
m
e
:
 
t
e
x
t
`
 
a
n
d
 
t
h
e
i
r
 
o
w
n
 
l
o
b
b
y
 
l
i
n
e
s
 
t
w
i
c
e
.
 
T
h
e
 
p
a
c
k
e
t
 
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
-
 
S
e
t
u
p
 
B
a
c
k
 
r
e
t
a
i
n
s
 
t
r
a
n
s
p
o
r
t
 
h
i
s
t
o
r
y
 
w
i
t
h
i
n
 
a
 
l
o
b
b
y
 
v
i
s
i
t
.
 
A
 
f
r
e
s
h
 
p
o
s
t
-
m
a
t
c
h
 
 
v
i
s
i
t
 
r
e
s
e
t
s
 
q
u
e
u
e
s
,
 
s
e
q
u
e
n
c
e
 
h
i
s
t
o
r
y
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
 
a
n
d
 
l
o
b
b
y
 
t
i
m
i
n
g
 
w
h
i
l
e
 
 
r
e
t
a
i
n
i
n
g
 
t
h
e
 
p
o
r
t
a
b
l
e
 
s
o
c
k
e
t
 
b
i
n
d
i
n
g
s
.
 
A
 
r
e
t
u
r
n
i
n
g
 
g
u
e
s
t
 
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
 
 
a
d
m
i
t
t
e
d
 
h
o
s
t
'
s
 
d
i
s
c
o
v
e
r
y
 
I
D
.
 
S
a
m
e
-
n
a
m
e
d
 
g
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
 
o
w
n
 
a
d
v
e
r
t
i
s
e
m
e
n
t
s
.
-
 
T
h
e
 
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
 
a
t
 
m
o
s
t
 
6
4
 
a
d
v
e
r
t
i
s
e
d
 
g
a
m
e
s
 
a
n
d
 
k
e
e
p
s
 
a
t
 
m
o
s
t
 
2
5
6
 
p
l
a
y
e
r
 
 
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
,
 
a
n
d
 
a
t
 
m
o
s
t
 
4
 
g
a
m
e
s
 
a
n
d
 
8
 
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
 
f
r
o
m
 
o
n
e
 
I
P
v
4
 
a
d
d
r
e
s
s
.
 
 
W
h
i
l
e
 
a
 
l
i
s
t
 
(
o
r
 
a
n
 
a
d
d
r
e
s
s
'
s
 
s
h
a
r
e
)
 
i
s
 
f
u
l
l
,
 
a
 
n
e
w
 
s
e
n
d
e
r
 
i
s
 
i
g
n
o
r
e
d
 
u
n
t
i
l
 
a
 
 
l
i
s
t
e
d
 
o
n
e
 
s
t
o
p
s
 
s
e
n
d
i
n
g
 
a
n
d
 
e
x
p
i
r
e
s
;
 
l
i
s
t
e
d
 
r
o
w
s
 
k
e
e
p
 
r
e
f
r
e
s
h
i
n
g
.
#
#
 
R
e
p
r
o
d
u
c
i
b
l
e
 
v
a
l
i
d
a
t
i
o
n
 
t
o
o
l
s
T
h
e
 
`
t
o
o
l
s
/
s
t
o
r
a
g
e
_
o
r
a
c
l
e
/
l
a
n
_
*
`
 
h
a
r
n
e
s
s
e
s
 
e
x
e
c
u
t
e
 
o
r
i
g
i
n
a
l
 
i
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
 
s
l
i
c
e
s
f
o
r
 
t
h
e
 
p
a
c
k
e
t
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
 
q
u
e
u
e
,
 
t
i
m
i
n
g
 
a
n
d
 
m
e
s
s
a
g
e
 
c
o
n
t
r
o
l
s
 
t
h
e
i
r
 
R
u
s
t
 
t
e
s
t
s
c
o
n
s
u
m
e
.
 
M
e
t
a
d
a
t
a
 
s
t
a
t
e
s
 
t
h
e
 
i
n
p
u
t
 
b
o
u
n
d
a
r
i
e
s
 
a
n
d
 
s
u
b
s
t
i
t
u
t
i
o
n
s
.
 
T
h
e
s
e
 
s
m
a
l
l
c
o
r
p
o
r
a
 
e
s
t
a
b
l
i
s
h
 
o
n
l
y
 
t
h
e
i
r
 
c
o
v
e
r
e
d
 
c
a
s
e
s
.
T
h
e
 
`
l
a
n
-
l
i
v
e
-
h
o
s
t
`
 
a
n
d
 
`
l
a
n
-
l
i
v
e
-
g
u
e
s
t
`
 
s
h
e
l
l
-
c
a
p
t
u
r
e
 
t
a
r
g
e
t
s
 
d
r
i
v
e
 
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
A
p
p
 
p
r
o
c
e
s
s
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
 
o
r
d
i
n
a
r
y
 
L
A
N
 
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
o
u
n
d
a
r
y
.
T
h
e
y
 
r
e
q
u
i
r
e
 
i
s
o
l
a
t
e
d
 
m
u
t
a
b
l
e
 
c
o
p
i
e
s
 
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
l
 
g
a
m
e
 
d
i
r
e
c
t
o
r
y
,
 
e
a
c
h
 
w
i
t
h
 
a
`
.
v
e
r
a
2
0
k
-
l
a
n
-
c
a
p
t
u
r
e
-
r
o
o
t
`
 
c
o
n
t
a
i
n
i
n
g
 
`
V
E
R
A
2
0
k
 
i
s
o
l
a
t
e
d
 
s
h
e
l
l
 
c
a
p
t
u
r
e
 
f
i
x
t
u
r
e
`
f
o
l
l
o
w
e
d
 
b
y
 
a
 
n
e
w
l
i
n
e
.
 
S
e
t
 
e
a
c
h
 
p
r
o
c
e
s
s
'
s
 
`
R
A
2
_
D
I
R
`
 
t
o
 
i
t
s
 
o
w
n
 
c
o
p
y
 
a
n
d
 
k
e
e
p
 
i
t
s
o
w
n
 
`
c
o
n
f
i
g
.
t
o
m
l
`
.
T
h
e
 
s
i
n
g
l
e
-
p
r
o
c
e
s
s
 
`
l
a
n
-
*
`
 
t
a
r
g
e
t
s
 
(
l
i
s
t
e
d
 
i
n
`
s
r
c
/
a
p
p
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
s
/
s
h
e
l
l
_
c
a
p
t
u
r
e
/
m
o
v
i
e
s
/
l
a
n
.
r
s
`
)
 
e
n
t
e
r
 
M
a
i
n
 
M
e
n
u
 
N
e
t
w
o
r
k
 
a
n
d
 
t
h
e
r
e
a
l
 
B
B
/
B
C
/
B
D
 
h
a
n
d
l
e
r
s
;
 
d
e
c
l
a
r
e
d
 
s
e
r
v
i
c
e
 
e
v
e
n
t
s
 
s
t
a
n
d
 
i
n
 
f
o
r
 
t
h
e
 
r
e
m
o
t
e
 
s
i
d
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
y
,
 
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
 
h
o
s
t
 
o
p
t
i
o
n
s
,
 
r
e
a
d
i
n
e
s
s
,
 
m
a
p
 
r
e
p
o
r
t
s
 
a
n
d
 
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
 
T
h
e
y
w
r
i
t
e
 
L
A
N
 
a
n
d
 
M
u
l
t
i
P
l
a
y
e
r
 
p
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
,
 
s
o
 
g
i
v
e
 
t
h
e
m
 
a
n
 
i
s
o
l
a
t
e
d
 
`
R
A
2
_
D
I
R
`
 
a
n
d
 
a
`
[
p
a
t
h
s
]
 
s
e
t
t
i
n
g
s
_
d
i
r
`
 
o
u
t
s
i
d
e
 
i
t
,
 
n
e
v
e
r
 
a
 
p
l
a
y
e
r
'
s
 
p
r
o
f
i
l
e
.
 
T
h
e
 
W
O
L
 
p
e
r
s
o
n
a
t
a
r
g
e
t
s
 
(
`
w
o
l
i
n
f
o
M
D
.
i
n
i
`
)
 
w
r
i
t
e
 
i
n
t
o
 
t
h
a
t
 
s
e
t
t
i
n
g
s
 
d
i
r
e
c
t
o
r
y
 
o
n
l
y
 
w
h
e
n
 
i
t
 
h
o
l
d
s
 
t
h
e
s
a
m
e
 
m
a
r
k
e
r
.
 
T
h
e
 
`
l
a
n
-
*
-
l
o
a
d
i
n
g
-
f
i
r
s
t
`
 
t
a
r
g
e
t
s
 
s
t
o
p
 
a
t
 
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
l
o
a
d
i
n
g
 
b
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
i
l
e
 
`
l
a
n
-
h
o
s
t
-
a
b
o
r
t
-
r
e
t
u
r
n
`
 
a
n
d
 
`
l
a
n
-
g
u
e
s
t
-
a
b
o
r
t
-
r
e
t
u
r
n
`
 
g
o
 
o
n
t
h
r
o
u
g
h
 
p
a
u
s
e
,
 
A
b
o
r
t
 
a
n
d
 
t
h
e
 
q
u
e
u
e
d
 
E
X
I
T
 
b
a
c
k
 
t
o
 
t
h
e
 
L
A
N
 
l
o
b
b
y
.
`
l
a
n
-
0
x
b
b
-
j
o
i
n
-
d
e
n
i
e
d
`
 
a
n
d
 
`
l
a
n
-
0
x
b
b
-
j
o
i
n
-
d
e
n
i
e
d
-
r
e
t
u
r
n
`
 
a
n
s
w
e
r
 
a
 
r
e
a
l
 
J
o
i
n
 
w
i
t
h
r
e
a
s
o
n
 
1
;
 
`
l
a
n
-
0
x
b
b
-
j
o
i
n
-
t
i
m
e
o
u
t
-
r
e
t
u
r
n
`
 
s
e
n
d
s
 
n
o
 
a
n
s
w
e
r
 
a
n
d
 
w
a
i
t
s
 
o
u
t
 
t
h
e
 
n
o
r
m
a
l
6
0
0
 
×
 
1
6
 
m
s
 
j
o
i
n
 
t
i
m
e
r
.
A
f
t
e
r
 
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
 
n
o
r
m
a
l
 
a
p
p
 
w
i
t
h
 
`
-
-
p
r
o
f
i
l
e
 
f
a
s
t
`
,
 
r
u
n
 
t
h
e
 
h
o
s
t
 
w
i
t
h
`
-
-
s
h
e
l
l
-
c
a
p
t
u
r
e
 
l
a
n
-
l
i
v
e
-
h
o
s
t
 
-
-
w
i
d
t
h
 
8
0
0
 
-
-
h
e
i
g
h
t
 
6
0
0
 
-
-
c
u
r
s
o
r
-
x
 
4
0
0
-
-
c
u
r
s
o
r
-
y
 
3
0
0
 
-
-
o
u
t
p
u
t
 
<
n
e
w
-
h
o
s
t
-
d
i
r
e
c
t
o
r
y
>
 
-
-
l
a
n
-
b
i
n
d
 
1
2
7
.
0
.
0
.
1
:
3
2
1
0
0
-
-
l
a
n
-
p
e
e
r
 
1
2
7
.
0
.
0
.
1
:
3
2
1
1
0
`
.
 
R
u
n
 
t
h
e
 
g
u
e
s
t
 
w
i
t
h
 
`
l
a
n
-
l
i
v
e
-
g
u
e
s
t
`
,
 
a
 
s
e
p
a
r
a
t
e
 
o
u
t
p
u
t
d
i
r
e
c
t
o
r
y
,
 
a
n
d
 
t
h
e
 
b
i
n
d
/
p
e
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
s
 
e
x
c
h
a
n
g
e
d
.
 
T
h
e
 
o
u
t
p
u
t
 
m
a
n
i
f
e
s
t
'
s
`
l
a
n
.
r
o
u
n
d
s
[
n
]
.
r
u
n
t
i
m
e
.
n
a
t
i
v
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
`
 
r
e
c
o
r
d
s
 
p
e
r
-
f
r
a
m
e
 
c
h
e
c
k
s
u
m
s
 
f
o
r
 
e
a
c
h
r
o
u
n
d
.
 
T
h
e
 
l
i
v
e
 
t
a
r
g
e
t
s
 
d
r
i
v
e
 
r
e
a
l
 
M
o
v
e
/
S
t
o
p
 
i
n
p
u
t
,
 
r
e
s
u
l
t
s
,
 
a
 
r
e
m
a
t
c
h
 
i
n
 
t
h
e
h
o
s
t
'
s
 
r
e
o
p
e
n
e
d
 
r
o
o
m
 
a
n
d
 
M
a
i
n
 
M
e
n
u
 
r
e
t
u
r
n
 
a
c
r
o
s
s
 
t
w
o
 
g
a
m
e
s
.
F
o
r
 
a
 
p
r
o
c
e
s
s
-
s
t
a
t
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
,
 
g
i
v
e
 
b
o
t
h
 
p
e
e
r
s
 
`
-
-
l
a
n
-
i
s
o
l
a
t
i
o
n
-
s
e
e
d
 
7
3
`
a
n
d
 
t
h
e
 
h
o
s
t
 
`
-
-
l
a
n
-
m
a
p
 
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
`
.
 
T
h
i
s
 
f
i
x
e
s
 
t
h
e
 
s
e
e
d
,
 
c
o
u
n
t
r
i
e
s
,
 
c
o
l
o
r
s
 
a
n
d
s
t
a
r
t
 
p
o
s
i
t
i
o
n
s
 
a
c
r
o
s
s
 
b
o
t
h
 
r
o
u
n
d
s
 
a
n
d
 
s
k
i
p
s
 
t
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
 
o
b
s
e
r
v
e
r
-
s
e
a
t
 
e
x
e
r
c
i
s
e
.
 
C
o
m
p
a
r
e
t
h
e
 
a
c
c
e
p
t
e
d
 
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
 
a
n
d
 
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
a
m
e
 
c
h
e
c
k
s
u
m
s
;
 
a
n
y
 
i
n
p
u
t
t
i
m
i
n
g
 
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
s
 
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
o
 
b
e
 
r
e
c
o
n
c
i
l
e
d
 
b
e
f
o
r
e
 
a
t
t
r
i
b
u
t
i
n
g
 
a
 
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
t
o
 
r
e
t
a
i
n
e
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
 
h
o
s
t
 
c
a
n
 
a
d
d
 
`
-
-
l
a
n
-
p
r
i
o
r
-
m
a
p
 
<
h
i
s
t
o
r
y
-
m
a
p
>
`
 
t
o
 
p
l
a
y
 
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
 
f
i
r
s
t
 
m
a
p
.
T
h
e
 
s
e
c
o
n
d
 
r
o
u
n
d
 
s
t
i
l
l
 
u
s
e
s
 
`
-
-
l
a
n
-
m
a
p
`
.
 
E
a
c
h
 
r
o
u
n
d
 
r
e
c
o
r
d
s
 
`
s
e
t
u
p
_
c
a
t
a
l
o
g
`
b
e
f
o
r
e
 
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
 
`
g
a
m
e
p
l
a
y
_
r
u
l
e
s
`
 
a
f
t
e
r
w
a
r
d
,
 
s
o
 
t
h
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
 
c
a
n
 
c
o
n
f
i
r
m
t
h
a
t
 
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
 
a
n
d
 
t
h
a
t
 
i
t
s
 
c
h
o
i
c
e
s
 
w
e
r
e
 
t
h
e
n
 
c
l
e
a
r
e
d
.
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
t
a
t
e
-
i
s
o
l
a
t
i
o
n
-
r
e
p
o
r
t
 
<
n
e
w
.
j
s
o
n
>
 
-
-
m
a
p
 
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
 
-
-
s
e
e
d
 
7
3
-
-
c
l
i
e
n
t
-
t
i
m
i
n
g
 
-
-
i
s
o
l
a
t
i
o
n
-
m
o
d
e
 
w
o
l
 
-
-
i
s
o
l
a
t
i
o
n
-
h
u
m
a
n
s
 
1
 
-
-
c
o
m
p
u
t
e
r
s
 
1
`
p
r
o
v
i
d
e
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
m
e
n
t
a
r
y
 
h
e
a
d
l
e
s
s
 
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
 
R
u
n
 
i
t
 
i
n
 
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
c
e
s
s
e
s
,
f
i
r
s
t
 
w
i
t
h
o
u
t
 
a
 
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
 
w
i
t
h
 
o
n
e
 
o
r
 
m
o
r
e
 
`
-
-
p
r
i
o
r
-
m
a
p
 
<
m
a
p
>
`
 
a
r
g
u
m
e
n
t
s
.
E
q
u
a
l
 
`
t
a
r
g
e
t
`
 
v
a
l
u
e
s
 
c
o
v
e
r
 
t
h
e
 
R
u
l
e
s
 
o
w
n
e
r
,
 
w
o
r
l
d
 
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
 
f
o
r
 
t
h
a
t
 
f
i
x
t
u
r
e
.
 
T
h
i
s
 
d
o
e
s
 
n
o
t
 
c
o
v
e
r
 
a
p
p
 
i
n
p
u
t
 
o
r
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
.
T
h
e
 
`
l
a
n
-
l
i
v
e
-
t
i
m
e
o
u
t
-
h
o
s
t
`
 
a
n
d
 
`
l
a
n
-
l
i
v
e
-
q
u
i
t
-
h
o
s
t
`
 
t
a
r
g
e
t
s
 
p
a
i
r
 
w
i
t
h
`
l
a
n
-
l
i
v
e
-
f
a
i
l
u
r
e
-
g
u
e
s
t
`
 
o
n
 
t
h
e
 
s
a
m
e
 
e
n
d
p
o
i
n
t
s
.
 
T
h
a
t
 
g
u
e
s
t
 
p
l
a
y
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
 
3
0
0
-
f
r
a
m
e
p
r
e
f
i
x
 
a
n
d
 
t
h
e
n
 
e
x
i
t
s
 
w
i
t
h
o
u
t
 
l
e
a
v
i
n
g
,
 
s
o
 
t
h
e
 
h
o
s
t
 
m
e
e
t
s
 
a
 
r
e
a
l
 
p
e
e
r
 
d
i
s
a
p
p
e
a
r
a
n
c
e
a
n
d
 
e
i
t
h
e
r
 
l
e
t
s
 
t
h
e
 
c
o
n
n
e
c
t
i
o
n
 
t
i
m
e
 
o
u
t
 
o
r
 
Q
u
i
t
s
 
f
r
o
m
 
t
h
e
 
w
a
i
t
 
d
i
a
l
o
g
.
T
h
i
s
 
l
o
o
p
b
a
c
k
 
e
x
a
m
p
l
e
 
a
l
o
n
e
 
d
o
e
s
 
n
o
t
 
e
s
t
a
b
l
i
s
h
 
s
e
p
a
r
a
t
e
-
m
a
c
h
i
n
e
 
o
r
 
s
c
a
l
e
 
c
o
v
e
r
a
g
e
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
e
r
s
 
d
o
 
n
o
t
 
n
e
e
d
 
t
h
e
s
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
 
f
l
a
g
s
.
 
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
 
r
e
s
u
l
t
s
 
b
e
l
o
n
g
 
i
n
t
h
e
 
t
a
s
k
'
s
 
v
a
l
i
d
a
t
i
o
n
 
r
e
c
o
r
d
s
,
 
n
o
t
 
t
h
e
 
t
r
e
e
.
T
h
e
 
`
o
n
l
i
n
e
-
l
i
v
e
-
h
o
s
t
`
 
a
n
d
 
`
o
n
l
i
n
e
-
l
i
v
e
-
g
u
e
s
t
`
 
t
a
r
g
e
t
s
 
p
l
a
y
 
a
 
m
a
t
c
h
 
i
n
 
a
 
V
E
R
A
 
r
o
o
m
 
o
n
t
h
e
 
d
e
p
l
o
y
e
d
 
l
o
b
b
y
 
a
n
d
 
r
e
l
a
y
 
(
`
V
E
R
A
2
0
K
_
L
O
B
B
Y
_
U
R
L
`
 
n
a
m
e
s
 
a
n
o
t
h
e
r
 
H
T
T
P
S
 
l
o
b
b
y
,
 
s
u
c
h
 
a
s
 
a
s
t
a
g
i
n
g
 
o
n
e
)
.
 
T
h
e
y
 
t
a
k
e
 
t
h
e
 
L
A
N
 
p
a
i
r
'
s
 
w
i
n
d
o
w
,
c
u
r
s
o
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
 
f
l
a
g
s
 
a
n
d
 
i
s
o
l
a
t
e
d
 
c
o
p
i
e
s
,
 
b
u
t
 
n
o
 
`
-
-
l
a
n
-
*
`
 
o
p
t
i
o
n
.
 
T
h
e
 
h
o
s
t
 
t
a
k
e
s
`
-
-
o
n
l
i
n
e
-
a
c
c
o
u
n
t
 
<
h
o
s
t
>
`
,
 
a
 
n
a
m
e
 
t
h
a
t
 
l
e
a
v
e
s
 
r
o
o
m
 
f
o
r
 
`
'
s
_
g
a
m
e
`
 
i
n
 
a
 
2
4
-
c
h
a
r
a
c
t
e
r
r
o
o
m
 
n
a
m
e
;
 
t
h
e
 
g
u
e
s
t
 
t
a
k
e
s
 
`
-
-
o
n
l
i
n
e
-
a
c
c
o
u
n
t
 
<
g
u
e
s
t
>
 
-
-
o
n
l
i
n
e
-
h
o
s
t
 
<
h
o
s
t
>
`
.
 
T
h
e
y
 
p
l
a
y
t
w
o
 
p
l
a
y
e
r
s
 
f
o
r
 
7
,
2
0
0
 
f
r
a
m
e
s
,
 
a
n
d
 
`
-
-
o
n
l
i
n
e
-
f
r
a
m
e
s
 
N
`
 
c
h
a
n
g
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
.
 
M
o
r
e
 
t
h
a
n
 
t
w
o
p
l
a
y
e
r
s
 
(
`
-
-
o
n
l
i
n
e
-
p
l
a
y
e
r
s
 
N
`
 
o
n
 
e
v
e
r
y
 
p
r
o
c
e
s
s
,
 
o
n
e
 
g
u
e
s
t
 
p
r
o
c
e
s
s
 
f
o
r
 
e
a
c
h
 
f
u
r
t
h
e
r
a
c
c
o
u
n
t
)
 
a
l
s
o
 
n
e
e
d
s
 
`
-
-
o
n
l
i
n
e
-
s
i
m
p
l
e
-
i
n
p
u
t
`
 
o
r
 
`
-
-
o
n
l
i
n
e
-
m
a
s
s
-
i
n
p
u
t
`
.
`
o
n
l
i
n
e
-
l
i
v
e
-
t
i
m
e
o
u
t
-
h
o
s
t
`
 
a
n
d
 
`
o
n
l
i
n
e
-
l
i
v
e
-
q
u
i
t
-
h
o
s
t
`
 
p
a
i
r
 
w
i
t
h
`
o
n
l
i
n
e
-
l
i
v
e
-
f
a
i
l
u
r
e
-
g
u
e
s
t
`
 
a
s
 
t
h
e
i
r
 
L
A
N
 
n
a
m
e
s
a
k
e
s
 
d
o
,
 
e
x
c
e
p
t
 
t
h
a
t
 
t
h
i
s
 
g
u
e
s
t
 
w
r
i
t
e
s
`
<
o
u
t
p
u
t
>
.
p
r
e
f
i
x
.
j
s
o
n
`
 
a
f
t
e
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
 
3
0
0
-
f
r
a
m
e
 
p
r
e
f
i
x
 
a
n
d
 
t
h
e
n
 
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
 
m
a
t
c
h
:
k
i
l
l
 
i
t
s
 
p
r
o
c
e
s
s
 
b
y
 
h
a
n
d
 
t
o
 
m
a
k
e
 
t
h
e
 
p
e
e
r
 
d
i
s
a
p
p
e
a
r
.
 
`
l
a
n
-
l
i
v
e
-
d
e
s
y
n
c
-
h
o
s
t
`
 
w
i
t
h
`
l
a
n
-
l
i
v
e
-
d
e
s
y
n
c
-
g
u
e
s
t
`
 
e
x
p
e
c
t
s
 
t
h
e
 
d
e
s
y
n
c
 
b
o
x
 
o
n
c
e
 
t
h
e
 
`
l
a
n
-
f
a
u
l
t
-
p
r
o
x
y
`
 
t
o
o
l
 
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
 
d
a
m
a
g
e
s
 
a
 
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
h
e
c
k
s
u
m
 
p
a
s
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
 
3
0
0
-
f
r
a
m
e
 
p
r
e
f
i
x
.
 
T
h
e
 
p
a
r
s
e
r
'
s
e
r
r
o
r
s
 
g
i
v
e
 
e
a
c
h
 
t
a
r
g
e
t
'
s
 
o
p
t
i
o
n
 
r
u
l
e
s
.
 
A
 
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
m
a
t
c
h
 
(
`
v
e
r
a
2
0
k
 
-
S
P
A
W
N
`
)
 
o
n
 
l
o
o
p
b
a
c
k
,
 
p
l
a
y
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
,
 
t
h
r
o
u
g
h
 
a
 
l
o
c
a
l
 
r
e
l
a
y
 
o
r
 
w
i
t
h
b
r
o
w
s
e
r
 
p
l
a
y
e
r
s
,
 
r
u
n
s
 
f
r
o
m
 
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
 
d
i
r
e
c
t
|
r
e
l
a
y
|
b
r
o
w
s
e
r
`
(
[
i
t
s
 
R
E
A
D
M
E
]
(
.
.
/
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
R
E
A
D
M
E
.
m
d
)
)
.
T
h
e
 
`
l
a
n
-
b
a
t
t
l
e
-
h
o
s
t
`
 
a
n
d
 
`
l
a
n
-
b
a
t
t
l
e
-
g
u
e
s
t
`
 
t
a
r
g
e
t
s
 
u
s
e
 
t
h
e
 
s
a
m
e
 
i
s
o
l
a
t
e
d
 
s
e
t
u
p
a
n
d
 
e
n
d
p
o
i
n
t
s
.
 
B
o
t
h
 
s
e
l
e
c
t
 
A
m
e
r
i
c
a
n
s
 
t
h
r
o
u
g
h
 
s
e
t
u
p
,
 
d
e
p
l
o
y
 
t
h
e
i
r
 
A
M
C
V
 
(
h
o
s
t
 
D
k
e
y
,
 
g
u
e
s
t
 
s
e
l
f
-
c
l
i
c
k
)
,
 
a
n
d
 
p
r
o
d
u
c
e
 
a
 
G
A
P
O
W
R
.
 
T
h
e
 
i
n
p
u
t
 
d
r
i
v
e
r
 
h
o
l
d
s
,
 
r
e
s
u
m
e
s
,
c
a
n
c
e
l
s
 
w
i
t
h
 
a
 
r
e
f
u
n
d
 
c
h
e
c
k
,
 
t
h
e
n
 
b
u
i
l
d
s
 
a
n
d
 
p
l
a
c
e
s
 
a
 
f
r
e
s
h
 
p
r
o
d
u
c
t
 
w
h
i
l
e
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
s
 
p
a
i
d
 
i
d
e
n
t
i
t
y
.
 
B
o
t
h
 
c
l
i
e
n
t
s
 
m
u
s
t
 
o
b
s
e
r
v
e
 
b
o
t
h
 
c
o
m
p
l
e
t
e
d
 
p
o
w
e
r
p
l
a
n
t
s
.
 
T
h
e
 
m
a
n
i
f
e
s
t
 
r
e
t
a
i
n
s
 
7
,
2
0
0
 
f
r
a
m
e
 
c
h
e
c
k
s
u
m
s
 
a
n
d
 
t
h
e
 
o
b
s
e
r
v
e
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
a
c
t
i
o
n
s
.
 
T
h
i
s
 
i
s
 
a
 
b
o
u
n
d
e
d
 
o
p
e
n
i
n
g
 
c
h
e
c
k
 
w
i
t
h
 
a
 
3
0
0
-
s
e
c
o
n
d
 
d
e
f
a
u
l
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
b
u
d
g
e
t
;
 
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
i
m
i
n
g
 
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
i
m
e
o
u
t
s
 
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
 
t
o
 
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
.
T
h
e
 
`
l
a
n
-
l
i
v
e
-
c
o
o
p
-
h
o
s
t
`
 
a
n
d
 
`
l
a
n
-
l
i
v
e
-
c
o
o
p
-
g
u
e
s
t
`
 
t
a
r
g
e
t
s
 
u
s
e
 
t
h
e
 
s
a
m
e
 
s
e
t
u
p
.
T
h
e
 
h
o
s
t
 
u
s
e
s
 
t
h
e
 
S
o
v
i
e
t
 
c
o
-
o
p
 
c
a
m
p
a
i
g
n
 
t
h
r
o
u
g
h
 
C
h
o
o
s
e
 
M
a
p
;
 
b
o
t
h
 
p
l
a
y
e
r
s
 
t
a
k
e
B
6
 
O
b
s
e
r
v
e
 
a
t
 
n
a
t
i
v
e
 
f
r
a
m
e
 
1
5
0
,
 
B
C
6
 
o
p
e
n
s
 
o
n
 
b
o
t
h
 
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
t
 
m
i
s
s
i
o
n
,
 
b
o
t
h
p
r
e
s
s
 
C
o
n
t
i
n
u
e
,
 
a
n
d
 
t
h
e
 
r
e
t
r
i
e
d
 
m
i
s
s
i
o
n
 
m
u
s
t
 
r
u
n
 
9
0
 
f
r
a
m
e
s
 
o
v
e
r
 
t
h
e
 
s
a
m
e
 
L
A
N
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
 
m
a
n
i
f
e
s
t
'
s
 
`
l
a
n
.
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
`
 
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
 
B
C
6
 
r
e
s
u
l
t
 
a
n
d
 
t
h
e
r
e
t
r
i
e
d
 
s
t
a
r
t
u
p
.
 
`
l
a
n
-
l
i
v
e
-
c
o
o
p
-
s
a
v
e
d
-
h
o
s
t
`
 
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
 
h
o
s
t
'
s
 
S
o
v
i
e
t
 
r
o
w
 
w
i
t
h
 
U
s
e
 
S
a
v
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
;
 
s
e
e
d
 
i
t
s
 
s
e
t
t
i
n
g
s
 
f
o
l
d
e
r
 
w
i
t
h
 
a
 
`
c
o
o
p
s
a
v
e
.
i
n
i
`
 
s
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
 
p
a
i
r
(
`
L
i
v
e
H
o
s
t
L
i
v
e
G
u
e
s
t
`
)
,
 
a
n
d
 
b
o
t
h
 
p
l
a
y
e
r
s
 
l
o
a
d
 
t
h
e
 
s
a
v
e
d
 
s
t
a
g
e
'
s
 
m
a
p
.
`
l
a
n
-
l
i
v
e
-
c
o
o
p
-
f
i
n
a
l
-
h
o
s
t
`
 
a
n
d
 
`
l
a
n
-
l
i
v
e
-
c
o
o
p
-
f
i
n
a
l
-
g
u
e
s
t
`
 
s
t
a
r
t
 
f
r
o
m
 
a
 
s
e
c
t
i
o
n
 
w
h
o
s
e
`
C
u
r
r
e
n
t
M
a
p
`
 
i
s
 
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
'
s
 
l
a
s
t
 
s
t
a
g
e
:
 
a
t
 
n
a
t
i
v
e
 
f
r
a
m
e
 
1
5
0
 
b
o
t
h
 
p
r
o
c
e
s
s
e
s
 
f
l
a
g
 
e
v
e
r
y
h
u
m
a
n
 
H
o
u
s
e
 
t
o
 
w
i
n
,
 
B
C
6
 
o
f
f
e
r
s
 
o
n
l
y
 
Q
u
i
t
,
 
b
o
t
h
 
p
r
e
s
s
 
i
t
 
a
n
d
 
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
-
e
n
d
 
d
i
a
l
o
g
`
0
x
B
C
7
`
 
o
p
e
n
s
.
 
T
h
e
 
h
o
s
t
 
s
t
a
y
s
 
o
n
 
i
t
;
 
t
h
e
 
g
u
e
s
t
 
p
r
e
s
s
e
s
 
C
o
n
t
i
n
u
e
 
b
a
c
k
 
t
o
 
t
h
e
 
l
o
b
b
y
.
T
h
e
 
`
o
n
l
i
n
e
-
l
i
v
e
-
c
o
o
p
-
h
o
s
t
`
 
a
n
d
 
`
o
n
l
i
n
e
-
l
i
v
e
-
c
o
o
p
-
g
u
e
s
t
`
 
t
a
r
g
e
t
s
 
p
l
a
y
 
t
h
e
 
s
a
m
e
 
c
a
m
p
a
i
g
n
i
n
 
a
 
V
E
R
A
 
r
o
o
m
 
o
n
 
t
h
e
 
d
e
p
l
o
y
e
d
 
l
o
b
b
y
 
a
n
d
 
r
e
l
a
y
.
 
E
a
c
h
t
a
k
e
s
 
`
-
-
o
n
l
i
n
e
-
a
c
c
o
u
n
t
 
<
n
a
m
e
>
`
;
 
t
h
e
 
g
u
e
s
t
 
a
l
s
o
 
t
a
k
e
s
 
`
-
-
o
n
l
i
n
e
-
h
o
s
t
 
<
h
o
s
t
 
n
a
m
e
>
`
.
 
T
h
e
h
o
s
t
 
u
s
e
s
 
t
h
e
 
S
o
v
i
e
t
 
r
o
w
 
t
h
r
o
u
g
h
 
C
h
o
o
s
e
 
M
a
p
 
a
n
d
 
t
h
e
 
g
u
e
s
t
 
j
o
i
n
s
.
 
A
t
 
n
a
t
i
v
e
 
f
r
a
m
e
 
1
5
0
b
o
t
h
 
f
l
a
g
 
e
v
e
r
y
 
h
u
m
a
n
 
H
o
u
s
e
 
t
o
 
w
i
n
,
 
b
o
t
h
 
p
r
e
s
s
 
B
C
6
'
s
 
C
o
n
t
i
n
u
e
,
 
a
n
d
 
t
h
e
 
k
e
p
t
 
r
o
o
m
 
c
o
m
e
s
b
a
c
k
 
o
n
 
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
g
e
 
w
i
t
h
 
n
o
 
`
T
X
T
_
S
A
V
E
_
C
A
M
P
_
A
V
A
I
L
A
B
L
E
`
 
l
i
n
e
 
i
n
 
e
i
t
h
e
r
 
s
e
t
u
p
'
s
 
c
h
a
t
;
t
h
e
 
h
o
s
t
 
s
t
a
r
t
s
 
i
t
 
a
n
d
 
i
t
 
m
u
s
t
 
r
u
n
 
9
0
 
f
r
a
m
e
s
.
 
T
h
e
 
m
a
n
i
f
e
s
t
'
s
`
l
a
n
.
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
`
 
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
 
B
C
6
 
r
e
s
u
l
t
,
 
t
h
e
 
r
o
o
m
'
s
 
n
e
x
t
 
m
a
p
 
a
n
d
 
i
t
s
 
s
t
a
r
t
u
p
.
T
h
e
 
`
o
n
l
i
n
e
-
l
i
v
e
-
w
a
t
c
h
`
 
t
a
r
g
e
t
 
c
h
e
c
k
s
 
[
w
a
t
c
h
i
n
g
]
(
#
w
a
t
c
h
i
n
g
)
 
f
r
o
m
 
a
 
t
h
i
r
d
 
a
c
c
o
u
n
t
.
 
I
t
t
a
k
e
s
 
`
-
-
o
n
l
i
n
e
-
a
c
c
o
u
n
t
 
<
w
a
t
c
h
e
r
>
`
 
a
n
d
 
`
-
-
o
n
l
i
n
e
-
h
o
s
t
 
<
h
o
s
t
 
n
a
m
e
>
`
,
 
b
o
t
h
 
r
e
q
u
i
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
u
s
e
s
 
e
v
e
r
y
 
o
t
h
e
r
 
o
n
l
i
n
e
 
o
p
t
i
o
n
:
 
t
h
e
 
h
o
s
t
'
s
 
m
a
t
c
h
 
s
e
t
s
 
t
h
e
 
r
e
s
t
.
 
F
r
o
m
 
t
h
e
 
s
e
t
t
l
e
d
o
n
l
i
n
e
 
l
o
b
b
y
 
i
t
 
w
a
i
t
s
,
 
w
i
t
h
 
o
n
l
y
 
t
h
e
 
g
a
m
e
'
s
 
o
w
n
 
5
-
s
e
c
o
n
d
 
l
i
s
t
 
p
o
l
l
,
 
u
n
t
i
l
 
t
h
e
 
w
a
t
c
h
l
i
s
t
 
s
h
o
w
s
 
a
 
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
 
w
h
o
s
e
 
p
l
a
y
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
 
t
h
e
 
h
o
s
t
,
 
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
a
t
 
r
o
w
 
a
n
d
p
r
e
s
s
e
s
 
J
o
i
n
.
 
T
h
e
 
g
r
a
n
t
,
 
t
h
e
 
m
a
p
 
a
n
d
 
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
 
s
t
r
e
a
m
 
m
u
s
t
 
b
r
i
n
g
 
i
t
 
i
n
t
o
 
t
h
e
 
m
a
t
c
h
a
s
 
a
 
w
a
t
c
h
e
r
 
w
i
t
h
 
i
t
s
 
f
o
l
l
o
w
e
d
 
p
l
a
y
e
r
'
s
 
s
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
 
w
h
o
l
e
 
m
a
p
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
e
t
h
e
r
t
h
e
 
g
a
m
e
 
w
a
s
 
c
a
t
c
h
i
n
g
 
u
p
 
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
 
w
h
e
r
e
 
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
 
d
e
l
a
y
e
d
 
p
r
e
s
e
n
t
,
 
t
h
e
n
r
e
q
u
i
r
e
s
 
3
0
0
 
m
o
r
e
 
f
r
a
m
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
 
s
t
o
p
:
 
a
 
d
e
s
y
n
c
'
s
 
"
S
c
e
n
a
r
i
o
s
 
d
o
 
n
o
t
 
m
a
t
c
h
.
"
 
o
r
 
a
 
l
o
s
t
r
e
l
a
y
'
s
 
m
e
s
s
a
g
e
 
f
a
i
l
s
 
i
t
.
 
I
t
 
p
r
e
s
s
e
s
 
T
a
b
 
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
 
o
n
 
t
h
e
 
p
l
a
y
e
r
 
i
t
 
s
t
a
r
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
 
m
u
s
t
 
p
a
s
s
 
a
n
o
t
h
e
r
 
p
l
a
y
e
r
 
a
n
d
 
t
h
e
 
o
b
s
e
r
v
e
r
'
s
 
s
i
d
e
b
a
r
;
 
o
n
l
y
 
t
h
e
 
o
b
s
e
r
v
e
r
'
s
s
i
d
e
b
a
r
 
m
a
y
 
s
h
o
w
 
t
h
e
 
w
h
o
l
e
 
m
a
p
.
 
A
 
r
i
g
h
t
 
d
r
a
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
 
m
i
d
d
l
e
 
m
u
s
t
 
t
h
e
n
m
o
v
e
 
t
h
e
 
v
i
e
w
 
w
i
t
h
i
n
 
1
0
 
s
e
c
o
n
d
s
 
(
i
t
 
t
u
r
n
s
 
l
e
f
t
 
h
a
l
f
w
a
y
,
 
f
o
r
 
a
 
v
i
e
w
 
a
l
r
e
a
d
y
 
a
t
 
t
h
e
m
a
p
'
s
 
r
i
g
h
t
 
e
d
g
e
)
,
 
t
h
e
n
 
E
s
c
a
p
e
 
m
u
s
t
 
r
e
t
u
r
n
 
i
t
 
t
o
 
t
h
e
 
o
n
l
i
n
e
 
l
o
b
b
y
,
 
a
n
d
 
i
t
 
l
e
a
v
e
s
 
f
o
r
t
h
e
 
M
a
i
n
 
M
e
n
u
.
R
u
n
 
i
t
 
b
e
s
i
d
e
 
`
o
n
l
i
n
e
-
l
i
v
e
-
h
o
s
t
`
 
a
n
d
 
`
o
n
l
i
n
e
-
l
i
v
e
-
g
u
e
s
t
`
 
f
o
r
 
t
w
o
 
o
t
h
e
r
a
c
c
o
u
n
t
s
.
 
S
e
t
 
t
h
e
i
r
 
`
-
-
o
n
l
i
n
e
-
f
r
a
m
e
s
`
 
s
o
 
t
h
e
 
m
a
t
c
h
 
l
a
s
t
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
 
l
i
s
t
 
p
o
l
l
 
(
u
p
 
t
o
5
 
s
e
c
o
n
d
s
)
,
 
t
h
e
 
g
r
a
n
t
e
d
 
v
i
e
w
i
n
g
 
d
e
l
a
y
 
a
n
d
 
3
0
0
 
f
r
a
m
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
 
w
a
t
c
h
e
r
 
c
a
t
c
h
e
s
 
u
p
.
T
o
 
s
e
e
 
c
a
t
c
h
-
u
p
 
o
n
 
a
 
t
w
o
-
m
i
n
u
t
e
 
s
t
r
e
a
m
,
 
j
o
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
 
t
w
o
 
m
i
n
u
t
e
s
 
i
n
t
o
 
t
h
e
 
m
a
t
c
h
.
T
h
e
 
h
o
s
t
'
s
 
r
o
o
m
 
m
u
s
t
 
a
l
l
o
w
 
w
a
t
c
h
i
n
g
.
 
Q
u
i
c
k
 
M
a
t
c
h
 
g
a
m
e
s
(
`
-
-
o
n
l
i
n
e
-
q
u
i
c
k
-
m
a
t
c
h
`
 
o
n
 
b
o
t
h
)
 
c
a
n
 
a
l
w
a
y
s
 
b
e
 
w
a
t
c
h
e
d
.
 
T
h
e
 
m
a
n
i
f
e
s
t
'
s
 
`
l
a
n
.
w
a
t
c
h
`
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
 
m
a
t
c
h
,
 
t
h
e
 
g
r
a
n
t
'
s
 
d
e
l
a
y
,
 
w
h
e
t
h
e
r
 
c
a
t
c
h
-
u
p
 
w
a
s
 
s
e
e
n
 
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
 
i
t
 
e
n
d
e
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
s
 
p
l
a
y
e
d
 
a
f
t
e
r
 
i
t
,
 
t
h
e
 
v
i
e
w
s
 
T
a
b
 
w
e
n
t
 
t
h
r
o
u
g
h
,
 
h
o
w
 
f
a
r
 
t
h
e
 
r
i
g
h
t
 
d
r
a
g
 
m
o
v
e
d
t
h
e
 
v
i
e
w
,
 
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
 
r
o
u
t
e
.
T
h
e
 
`
l
a
n
-
l
i
v
e
-
d
e
s
y
n
c
-
h
o
s
t
`
 
a
n
d
 
`
l
a
n
-
l
i
v
e
-
d
e
s
y
n
c
-
g
u
e
s
t
`
 
t
a
r
g
e
t
s
 
u
s
e
 
t
h
e
 
i
s
o
l
a
t
e
d
 
s
e
t
u
p
o
f
 
`
l
a
n
-
l
i
v
e
-
h
o
s
t
`
 
a
n
d
 
`
l
a
n
-
l
i
v
e
-
g
u
e
s
t
`
 
a
n
d
 
c
h
e
c
k
 
t
h
a
t
 
a
 
c
h
e
c
k
s
u
m
 
m
i
s
m
a
t
c
h
 
e
n
d
s
 
a
 
L
A
N
m
a
t
c
h
 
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
.
 
A
f
t
e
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
 
3
0
0
-
f
r
a
m
e
 
p
r
e
f
i
x
 
e
a
c
h
 
w
r
i
t
e
s
`
<
o
u
t
p
u
t
>
.
p
r
e
f
i
x
.
j
s
o
n
`
 
a
n
d
 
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
s
 
p
e
e
r
'
s
 
d
a
m
a
g
e
d
 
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
h
e
c
k
s
u
m
;
 
e
a
c
h
 
m
u
s
t
t
h
e
n
 
g
e
t
 
t
h
e
 
o
u
t
-
o
f
-
s
y
n
c
 
d
i
a
l
o
g
,
 
p
r
e
s
s
 
S
t
o
p
 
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
 
t
o
 
t
h
e
 
s
e
t
t
l
e
d
 
L
A
N
 
l
o
b
b
y
.
 
T
h
e
`
l
a
n
-
f
a
u
l
t
-
p
r
o
x
y
`
 
t
o
o
l
 
d
o
e
s
 
t
h
e
 
d
a
m
a
g
e
 
a
n
d
 
i
s
 
a
b
s
e
n
t
 
f
r
o
m
 
g
a
m
e
 
b
u
i
l
d
s
;
 
b
u
i
l
d
 
i
t
 
w
i
t
h
`
p
y
t
h
o
n
 
-
m
 
t
o
o
l
s
.
c
a
r
g
o
_
r
u
n
 
-
-
 
b
u
i
l
d
 
-
-
p
r
o
f
i
l
e
 
f
a
s
t
 
-
p
 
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
 
-
-
f
e
a
t
u
r
e
s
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
 
-
-
b
i
n
 
l
a
n
-
f
a
u
l
t
-
p
r
o
x
y
`
.
 
S
t
a
r
t
 
i
t
 
f
i
r
s
t
 
w
i
t
h
 
`
-
-
h
o
s
t
-
p
r
o
x
y
1
2
7
.
0
.
0
.
1
:
3
2
1
2
0
 
-
-
g
u
e
s
t
-
p
r
o
x
y
 
1
2
7
.
0
.
0
.
1
:
3
2
1
3
0
 
-
-
h
o
s
t
 
1
2
7
.
0
.
0
.
1
:
3
2
1
0
0
 
-
-
g
u
e
s
t
1
2
7
.
0
.
0
.
1
:
3
2
1
1
0
 
-
-
t
i
m
e
o
u
t
 
1
8
0
0
`
,
 
t
h
e
n
 
t
h
e
 
h
o
s
t
 
w
i
t
h
 
`
-
-
l
a
n
-
b
i
n
d
 
1
2
7
.
0
.
0
.
1
:
3
2
1
0
0
-
-
l
a
n
-
p
e
e
r
 
1
2
7
.
0
.
0
.
1
:
3
2
1
3
0
`
 
a
n
d
 
t
h
e
 
g
u
e
s
t
 
w
i
t
h
 
`
-
-
l
a
n
-
b
i
n
d
 
1
2
7
.
0
.
0
.
1
:
3
2
1
1
0
 
-
-
l
a
n
-
p
e
e
r
1
2
7
.
0
.
0
.
1
:
3
2
1
2
0
`
,
 
s
o
 
e
a
c
h
 
p
l
a
y
e
r
 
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
 
o
t
h
e
r
 
o
n
l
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
 
p
r
o
x
y
.
 
O
n
c
e
 
b
o
t
h
p
r
e
f
i
x
 
f
i
l
e
s
 
e
x
i
s
t
,
 
w
r
i
t
e
 
`
A
R
M
`
 
a
n
d
 
a
 
n
e
w
l
i
n
e
 
t
o
 
t
h
e
 
p
r
o
x
y
'
s
 
s
t
a
n
d
a
r
d
 
i
n
p
u
t
:
 
i
t
 
t
h
e
n
f
l
i
p
s
 
o
n
e
 
b
i
t
 
o
f
 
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
 
i
n
 
t
h
e
 
n
e
x
t
 
c
o
m
m
a
n
d
-
f
r
e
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
 
e
a
c
h
 
w
a
y
 
a
n
d
 
p
a
s
s
e
s
e
v
e
r
y
 
o
t
h
e
r
 
d
a
t
a
g
r
a
m
 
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
 
W
r
i
t
e
 
`
S
T
O
P
`
 
a
f
t
e
r
 
b
o
t
h
 
c
a
p
t
u
r
e
s
 
f
i
n
i
s
h
.
 
T
h
e
 
p
r
o
x
y
p
r
i
n
t
s
 
o
n
e
 
J
S
O
N
 
l
i
n
e
 
p
e
r
 
s
t
e
p
 
o
n
 
s
t
a
n
d
a
r
d
 
o
u
t
p
u
t
,
 
a
n
d
 
e
x
i
t
s
 
w
i
t
h
 
a
n
 
e
r
r
o
r
 
i
f
 
a
r
m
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
 
h
a
s
 
s
e
e
n
 
b
o
t
h
 
p
l
a
y
e
r
s
 
p
a
s
t
 
f
r
a
m
e
 
3
0
0
.