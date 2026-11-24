/
/
!
 
G
r
o
u
n
d
e
d
 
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
r
i
t
e
s
 
s
h
a
r
e
d
 
b
y
 
m
o
v
e
m
e
n
t
 
a
n
d
 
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
!
/
/
!
 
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
 
@
 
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
`
 
(
[
`
s
e
t
_
h
e
i
g
h
t
`
]
)
 
s
a
m
p
l
e
s
 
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
/
/
!
 
w
o
r
l
d
 
X
Y
 
t
h
r
o
u
g
h
 
G
e
t
G
r
o
u
n
d
H
e
i
g
h
t
 
@
 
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
,
 
t
h
e
n
 
a
d
d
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
/
/
!
 
O
n
B
r
i
d
g
e
 
o
f
f
s
e
t
.
 
C
a
l
l
e
r
s
 
o
w
n
 
c
a
d
e
n
c
e
:
 
D
r
i
v
e
/
S
h
i
p
 
r
e
s
i
d
u
a
l
 
m
o
v
e
m
e
n
t
 
d
o
e
s
/
/
!
 
n
o
t
 
c
a
l
l
 
t
h
i
s
 
s
e
t
t
e
r
 
a
n
d
 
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
 
l
a
s
t
 
r
a
w
 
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
 
Z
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
:
:
P
a
t
h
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
O
b
j
e
c
t
S
u
b
s
t
r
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
e
p
t
o
n
:
:
{
    BRIDGE_DECK_HEIGHT_LEPTONS, GROUND_LEVEL_HEIGHT_LEPTONS, ground_height_leptons,
}
;
/
/
/
 
W
o
r
l
d
 
p
o
s
i
t
i
o
n
 
i
n
 
i
s
o
m
e
t
r
i
c
 
c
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
 
p
l
u
s
 
s
u
b
-
c
e
l
l
 
l
e
p
t
o
n
 
o
f
f
s
e
t
.
/
/
/
/
/
/
 
R
A
2
 
u
s
e
s
 
l
e
p
t
o
n
s
 
a
s
 
i
t
s
 
s
p
a
t
i
a
l
 
u
n
i
t
 
(
2
5
6
 
l
e
p
t
o
n
s
 
=
 
1
 
c
e
l
l
)
.
 
W
e
 
s
t
o
r
e
 
t
h
e
/
/
/
 
c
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
 
(
r
x
,
 
r
y
)
 
p
l
u
s
 
a
 
s
u
b
-
c
e
l
l
 
l
e
p
t
o
n
 
o
f
f
s
e
t
 
(
s
u
b
_
x
,
 
s
u
b
_
y
)
 
t
o
/
/
/
 
g
e
t
 
s
u
b
-
c
e
l
l
 
p
r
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
o
u
t
 
o
v
e
r
f
l
o
w
i
n
g
 
S
i
m
F
i
x
e
d
 
o
n
 
l
a
r
g
e
 
m
a
p
s
.
/
/
/
/
/
/
 
I
t
 
i
s
 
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
+
0
x
9
C
.
.
+
0
x
A
4
`
)
,
 
o
w
n
e
d
 
b
y
 
t
h
i
s
/
/
/
 
m
o
d
u
l
e
.
 
I
t
s
 
w
r
i
t
e
r
s
 
a
r
e
 
t
h
e
 
g
a
m
e
m
d
 
L
o
c
a
t
i
o
n
 
w
r
i
t
e
s
:
 
S
e
t
L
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
 
(
[
`
S
e
l
f
:
:
p
u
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
p
u
t
_
w
o
r
l
d
_
x
y
`
]
)
,
 
t
h
e
 
i
n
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
p
u
t
_
c
e
l
l
_
o
f
f
s
e
t
`
]
)
,
 
t
h
e
 
Z
 
s
t
o
r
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
p
u
t
_
z
`
]
)
,
 
S
e
t
H
e
i
g
h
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
s
e
t
_
h
e
i
g
h
t
`
]
)
,
 
V
E
R
A
'
s
 
l
e
v
e
l
 
c
a
c
h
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
_
l
e
v
e
l
`
]
,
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
p
u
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
_
w
i
t
h
_
l
e
v
e
l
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
o
p
y
_
l
e
v
e
l
_
f
r
o
m
`
]
)
 
a
n
d
 
t
h
e
/
/
/
 
w
h
o
l
e
-
L
o
c
a
t
i
o
n
 
c
o
p
y
 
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
o
p
y
_
f
r
o
m
`
]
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
 
P
o
s
i
t
i
o
n
 
{
 
 
 
 
/
/
/
 
I
s
o
m
e
t
r
i
c
 
c
e
l
l
 
X
 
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
 
 
 
 
r
x
:
 
u
1
6
,
 
 
 
 
/
/
/
 
I
s
o
m
e
t
r
i
c
 
c
e
l
l
 
Y
 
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
 
 
 
 
r
y
:
 
u
1
6
,
 
 
 
 
/
/
/
 
E
l
e
v
a
t
i
o
n
 
l
e
v
e
l
 
(
0
 
=
 
g
r
o
u
n
d
)
.
 
E
a
c
h
 
l
e
v
e
l
 
i
s
 
1
5
p
x
 
v
i
s
u
a
l
 
o
f
f
s
e
t
.
 
 
 
 
z
:
 
u
8
,
 
 
 
 
/
/
/
 
E
x
a
c
t
 
n
a
t
i
v
e
 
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
 
Z
,
 
i
n
 
s
i
g
n
e
d
 
l
e
p
t
o
n
s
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
 
m
o
v
e
m
e
n
t
 
r
e
t
a
i
n
s
 
r
a
m
p
 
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
e
 
n
a
t
i
v
e
 
h
e
i
g
h
t
-
w
r
i
t
e
 
p
o
i
n
t
s
;
 
 
 
 
/
/
/
 
D
r
i
v
e
/
S
h
i
p
 
r
e
s
i
d
u
a
l
 
X
Y
 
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
 
c
a
n
 
r
e
t
a
i
n
 
a
n
 
e
a
r
l
i
e
r
 
s
a
m
p
l
e
d
 
Z
.
 
 
 
 
/
/
/
 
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
 
a
l
s
o
 
r
e
t
a
i
n
s
 
i
t
s
 
s
i
g
n
e
d
 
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
 
r
e
m
a
i
n
d
e
r
 
a
f
t
e
r
 
e
x
i
t
.
 
 
 
 
/
/
/
 
N
e
i
t
h
e
r
 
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
 
b
e
 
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
e
d
 
f
r
o
m
 
t
h
e
 
c
o
a
r
s
e
 
`
z
`
 
l
e
v
e
l
 
o
r
 
 
 
 
/
/
/
 
i
n
d
i
s
c
r
i
m
i
n
a
t
e
l
y
 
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
u
r
f
a
c
e
 
o
n
 
i
d
l
e
 
t
i
c
k
s
.
 
 
 
 
/
/
/
 
N
o
n
e
 
i
s
 
t
h
e
 
l
e
g
a
c
y
 
c
o
a
r
s
e
/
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
-
a
l
t
i
t
u
d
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
a
t
i
o
n
.
 
 
 
 
#
[
s
e
r
d
e
(
d
e
f
a
u
l
t
)
]
 
 
 
 
e
x
a
c
t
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
:
 
O
p
t
i
o
n
<
i
3
2
>
,
 
 
 
 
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
 
l
e
p
t
o
n
 
o
f
f
s
e
t
 
X
 
(
0
.
.
2
5
6
)
.
 
1
2
8
 
=
 
c
e
l
l
 
c
e
n
t
e
r
.
 
 
 
 
/
/
/
 
P
r
o
v
i
d
e
s
 
s
u
b
-
c
e
l
l
 
p
r
e
c
i
s
i
o
n
 
f
o
r
 
s
m
o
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
 
a
n
d
 
a
c
c
u
r
a
t
e
 
r
a
n
g
e
 
c
h
e
c
k
s
.
 
 
 
 
s
u
b
_
x
:
 
S
i
m
F
i
x
e
d
,
 
 
 
 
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
 
l
e
p
t
o
n
 
o
f
f
s
e
t
 
Y
 
(
0
.
.
2
5
6
)
.
 
1
2
8
 
=
 
c
e
l
l
 
c
e
n
t
e
r
.
 
 
 
 
s
u
b
_
y
:
 
S
i
m
F
i
x
e
d
,
}
i
m
p
l
 
P
o
s
i
t
i
o
n
 
{
 
 
 
 
/
/
/
 
C
e
l
l
 
(
`
r
x
`
,
 
`
r
y
`
)
 
a
t
 
l
e
v
e
l
 
`
z
`
,
 
w
i
t
h
 
t
h
e
 
e
x
a
c
t
 
Z
 
a
n
d
 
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
 
o
f
f
s
e
t
.
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
n
e
w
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
 
 
 
 
 
 
 
 
z
:
 
u
8
,
 
 
 
 
 
 
 
 
e
x
a
c
t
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
:
 
O
p
t
i
o
n
<
i
3
2
>
,
 
 
 
 
 
 
 
 
s
u
b
_
x
:
 
S
i
m
F
i
x
e
d
,
 
 
 
 
 
 
 
 
s
u
b
_
y
:
 
S
i
m
F
i
x
e
d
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
 
 
 
 
 
 
 
 
 
 
 
 
r
x
,
 
 
 
 
 
 
 
 
 
 
 
 
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
z
,
 
 
 
 
 
 
 
 
 
 
 
 
e
x
a
c
t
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
,
 
 
 
 
 
 
 
 
 
 
 
 
s
u
b
_
x
,
 
 
 
 
 
 
 
 
 
 
 
 
s
u
b
_
y
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
I
s
o
m
e
t
r
i
c
 
c
e
l
l
 
X
 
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
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
r
x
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
r
x
 
 
 
 
}
 
 
 
 
/
/
/
 
I
s
o
m
e
t
r
i
c
 
c
e
l
l
 
Y
 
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
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
r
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
 
u
1
6
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
y
 
 
 
 
}
 
 
 
 
/
/
/
 
E
l
e
v
a
t
i
o
n
 
l
e
v
e
l
 
(
0
 
=
 
g
r
o
u
n
d
)
.
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
z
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
8
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
z
 
 
 
 
}
 
 
 
 
/
/
/
 
E
x
a
c
t
 
n
a
t
i
v
e
 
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
 
Z
,
 
i
n
 
s
i
g
n
e
d
 
l
e
p
t
o
n
s
;
 
s
e
e
 
t
h
e
 
f
i
e
l
d
.
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
e
x
a
c
t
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
i
3
2
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
e
x
a
c
t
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
 
l
e
p
t
o
n
 
o
f
f
s
e
t
 
X
 
(
0
.
.
2
5
6
)
.
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
s
u
b
_
x
(
&
s
e
l
f
)
 
-
>
 
S
i
m
F
i
x
e
d
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
b
_
x
 
 
 
 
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
 
l
e
p
t
o
n
 
o
f
f
s
e
t
 
Y
 
(
0
.
.
2
5
6
)
.
 
 
 
 
p
u
b
 
c
o
n
s
t
 
f
n
 
s
u
b
_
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
 
S
i
m
F
i
x
e
d
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
b
_
y
 
 
 
 
}
 
 
 
 
/
/
/
 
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
L
o
c
a
t
i
o
n
 
@
 
0
x
0
0
5
F
6
9
4
0
`
:
 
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
 
b
e
c
o
m
e
s
 
`
c
o
o
r
d
`
.
 
 
 
 
p
u
b
 
f
n
 
p
u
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
m
u
t
 
s
e
l
f
,
 
c
o
o
r
d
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
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
u
t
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
[
c
o
o
r
d
.
x
,
 
c
o
o
r
d
.
y
]
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
p
u
t
_
z
(
c
o
o
r
d
.
z
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
S
t
o
r
e
 
a
 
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
 
w
o
r
l
d
 
X
Y
,
 
S
e
t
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
 
X
 
a
n
d
 
Y
 
(
`
+
0
x
9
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
 
Z
 
k
e
p
t
.
 
O
n
 
t
h
e
 
m
a
p
 
t
h
e
 
c
e
l
l
 
i
s
 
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
1
B
E
A
0
`
:
 
e
a
c
h
 
a
x
i
s
 
d
i
v
i
d
e
d
 
b
y
 
2
5
6
 
t
o
w
a
r
d
 
z
e
r
o
)
 
a
n
d
 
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
 
t
h
e
 
 
 
 
/
/
/
 
r
e
m
a
i
n
d
e
r
.
 
O
f
f
 
i
t
 
t
h
e
 
u
n
s
i
g
n
e
d
 
c
e
l
l
 
c
l
a
m
p
s
 
t
o
 
0
 
o
r
 
6
5
5
3
5
 
a
n
d
 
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
 
r
e
s
t
,
 
s
o
 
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
r
 
1
6
-
b
i
t
-
a
l
i
a
s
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
 
f
r
o
m
 
-
3
2
7
6
8
 
t
o
 
 
 
 
/
/
/
 
6
5
5
3
5
 
*
 
2
5
6
 
+
 
3
2
7
6
7
 
s
t
i
l
l
 
r
e
a
d
s
 
b
a
c
k
 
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
`
]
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
e
l
l
 
w
o
r
d
 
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
a
t
 
f
u
l
l
 
X
Y
.
 
 
 
 
/
/
/
 
B
e
y
o
n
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
 
o
v
e
r
f
l
o
w
s
 
(
a
 
d
e
b
u
g
 
p
a
n
i
c
,
 
a
 
w
r
a
p
 
i
n
 
 
 
 
/
/
/
 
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
e
r
e
 
n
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
 
a
n
y
 
`
i
3
2
`
;
 
n
o
 
m
o
v
e
r
 
o
n
 
a
 
m
a
p
 
r
e
a
c
h
e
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
 
f
n
 
p
u
t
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
m
u
t
 
s
e
l
f
,
 
x
y
:
 
[
i
3
2
;
 
2
]
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
[
x
,
 
y
]
 
=
 
x
y
;
 
 
 
 
 
 
 
 
l
e
t
 
c
e
l
l
_
x
 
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
(
x
)
.
c
l
a
m
p
(
0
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
u
1
6
:
:
M
A
X
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
e
l
l
_
y
 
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
(
y
)
.
c
l
a
m
p
(
0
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
u
1
6
:
:
M
A
X
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
x
 
=
 
c
e
l
l
_
x
 
a
s
 
u
1
6
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
y
 
=
 
c
e
l
l
_
y
 
a
s
 
u
1
6
;
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
b
_
x
 
=
 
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
s
u
b
(
c
e
l
l
_
x
 
*
 
2
5
6
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
b
_
y
 
=
 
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
s
u
b
(
c
e
l
l
_
y
 
*
 
2
5
6
)
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
T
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
 
X
Y
 
i
n
s
i
d
e
 
i
t
s
 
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
:
 
t
h
e
 
c
e
l
l
 
s
t
a
y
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
 
s
u
b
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
 
b
e
c
o
m
e
s
 
(
`
s
u
b
_
x
`
,
 
`
s
u
b
_
y
`
)
,
 
w
h
i
c
h
 
a
 
W
a
l
k
 
s
t
e
p
 
m
a
y
 
c
a
r
r
y
 
 
 
 
/
/
/
 
p
a
s
t
 
t
h
e
 
c
e
l
l
'
s
 
e
d
g
e
.
 
W
a
l
k
 
s
t
a
g
e
s
 
i
t
s
 
s
t
e
p
'
s
 
p
r
o
p
o
s
e
d
 
X
Y
 
t
h
i
s
 
w
a
y
 
f
o
r
 
t
h
e
 
 
 
 
/
/
/
 
c
r
o
s
s
i
n
g
 
t
e
s
t
 
(
n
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
 
i
t
 
i
n
 
a
 
l
o
c
a
l
 
a
n
d
 
s
e
t
s
 
i
t
 
a
t
 
`
0
x
0
0
7
5
C
2
0
F
`
,
 
 
 
 
/
/
/
 
o
r
 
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
 
L
o
c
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
 
c
r
o
s
s
i
n
g
 
a
t
 
`
0
x
0
0
7
5
C
1
2
E
`
)
;
 
a
 
n
a
v
a
l
 
 
 
 
/
/
/
 
f
a
c
t
o
r
y
'
s
 
e
x
i
t
 
p
u
t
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
 
a
t
 
t
h
e
 
c
e
l
l
 
c
e
n
t
r
e
 
a
f
t
e
r
 
t
h
e
 
`
+
0
x
1
B
4
`
 
 
 
 
/
/
/
 
S
e
t
L
o
c
a
t
i
o
n
;
 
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
 
i
n
f
a
n
t
r
y
 
t
a
k
e
s
 
i
t
s
 
s
u
b
-
c
e
l
l
 
s
p
o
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
u
t
_
c
e
l
l
_
o
f
f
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
 
s
u
b
_
x
:
 
S
i
m
F
i
x
e
d
,
 
s
u
b
_
y
:
 
S
i
m
F
i
x
e
d
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
b
_
x
 
=
 
s
u
b
_
x
;
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
b
_
y
 
=
 
s
u
b
_
y
;
 
 
 
 
}
 
 
 
 
/
/
/
 
T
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
+
0
x
A
4
`
)
 
i
n
 
s
i
g
n
e
d
 
l
e
p
t
o
n
s
,
 
a
s
 
e
v
e
r
y
 
 
 
 
/
/
/
 
S
e
t
L
o
c
a
t
i
o
n
,
 
S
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
0
x
0
0
5
F
5
F
F
F
`
,
 
`
0
x
0
0
5
F
6
0
4
7
`
)
,
 
S
e
t
Z
 
(
`
0
x
0
0
5
F
6
0
7
A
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
F
6
0
9
2
`
)
 
a
n
d
 
t
h
e
 
f
a
l
l
 
i
n
 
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
A
I
`
 
(
`
0
x
0
0
5
F
3
F
5
2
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
F
3
F
6
0
`
)
 
s
t
o
r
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
u
t
_
z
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
 
z
:
 
i
3
2
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
e
x
a
c
t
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
 
=
 
S
o
m
e
(
z
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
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
 
@
 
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
`
 
(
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
 
v
t
a
b
l
e
'
s
 
`
+
0
x
1
C
C
`
)
 
 
 
 
/
/
/
 
w
r
i
t
i
n
g
 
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
:
 
[
`
z
_
a
t
_
h
e
i
g
h
t
`
]
 
o
v
e
r
 
t
h
e
 
g
r
o
u
n
d
 
u
n
d
e
r
 
i
t
s
 
X
Y
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
C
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
 
h
o
l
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
 
t
h
r
o
u
g
h
 
a
 
b
o
r
r
o
w
 
c
a
l
l
 
t
h
i
s
 
w
h
e
r
e
 
n
a
t
i
v
e
 
r
u
n
s
 
 
 
 
/
/
/
 
S
e
t
H
e
i
g
h
t
 
u
n
m
a
r
k
e
d
:
 
b
e
t
w
e
e
n
 
M
a
r
k
(
R
E
M
O
V
E
)
 
a
n
d
 
M
a
r
k
(
P
U
T
)
,
 
o
r
 
w
i
t
h
 
`
+
0
x
7
4
`
 
 
 
 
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
 
a
r
o
u
n
d
 
i
t
,
 
a
s
 
D
r
i
v
e
 
(
`
0
x
0
0
4
B
1
A
8
8
`
,
 
`
0
x
0
0
4
B
2
0
9
F
`
)
 
a
n
d
 
W
a
l
k
 
 
 
 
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
5
C
1
F
B
`
)
 
d
o
.
 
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
h
e
i
g
h
t
`
]
 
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
 
f
o
r
 
 
 
 
/
/
/
 
a
n
 
o
b
j
e
c
t
 
i
d
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
W
i
t
h
o
u
t
 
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
 
m
o
v
e
m
e
n
t
 
h
o
s
t
s
 
t
h
a
t
 
p
a
s
s
 
t
h
e
i
r
 
 
 
 
/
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
 
t
a
k
e
 
t
h
e
 
c
e
l
l
'
s
 
l
e
v
e
l
 
a
n
d
 
s
l
o
p
e
 
f
r
o
m
 
i
t
.
 
O
t
h
e
r
w
i
s
e
 
(
m
a
p
l
e
s
s
 
 
 
 
/
/
/
 
f
i
x
t
u
r
e
s
)
 
e
v
e
r
y
 
l
o
o
k
u
p
 
w
o
u
l
d
 
b
e
 
t
h
e
 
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
 
w
h
o
s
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
 
g
r
o
u
n
d
 
i
s
    /// flat level 0. An unsupported slope leaves Z unchanged.
 
 
 
 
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
h
e
i
g
h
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
 
 
 
 
 
 
 
 
p
a
t
h
_
g
r
i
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
P
a
t
h
G
r
i
d
>
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
w
o
r
l
d
_
x
y
 
=
 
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
s
e
l
f
)
;
 
 
 
 
 
 
 
 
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
_
z
_
a
t
_
x
y
(
w
o
r
l
d
_
x
y
,
 
t
e
r
r
a
i
n
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
p
u
t
_
z
(
d
e
c
k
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
h
e
i
g
h
t
)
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
        let ground = ground_at(world_xy, terrain, path_grid).unwrap_or(Ok(0));
        if let Some(ground) = supported_ground(ground, world_xy) {
            self.put_z(z_at_height(ground, height, on_bridge));
        }
 
 
 
 
}
 
 
 
 
/
/
/
 
S
t
o
r
e
 
t
h
e
 
l
e
v
e
l
 
o
f
 
t
h
e
 
c
e
l
l
 
t
h
e
 
o
b
j
e
c
t
 
h
a
s
 
e
n
t
e
r
e
d
,
 
o
f
 
t
e
r
r
a
i
n
 
l
e
v
e
l
 
 
 
 
/
/
/
 
`
c
e
l
l
_
l
e
v
e
l
`
 
(
t
h
e
 
c
e
l
l
'
s
 
r
a
w
 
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
)
:
 
 
 
 
/
/
/
 
[
`
s
t
o
r
e
d
_
l
e
v
e
l
`
]
(
s
u
p
e
r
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
_
b
r
i
d
g
e
:
:
s
t
o
r
e
d
_
l
e
v
e
l
)
,
 
t
h
a
t
 
l
e
v
e
l
 
 
 
 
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
e
c
k
 
w
h
e
n
 
O
n
B
r
i
d
g
e
,
 
a
s
 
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
 
@
 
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
`
 
 
 
 
/
/
/
 
p
l
a
c
e
s
 
Z
 
a
t
 
h
e
i
g
h
t
 
0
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
o
r
e
_
c
e
l
l
_
l
e
v
e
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
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
z
 
=
 
s
u
p
e
r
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
_
b
r
i
d
g
e
:
:
s
t
o
r
e
d
_
l
e
v
e
l
(
c
e
l
l
_
l
e
v
e
l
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
;
 
 
 
 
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
_
l
e
v
e
l
`
]
 
f
o
r
 
a
 
c
e
l
l
 
t
h
a
t
 
m
a
y
 
c
a
r
r
y
 
a
 
f
i
x
e
d
 
 
 
 
/
/
/
 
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
 
(
`
d
e
c
k
`
,
 
i
n
 
w
h
o
l
e
 
l
e
v
e
l
s
)
:
 
a
n
 
O
n
B
r
i
d
g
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
n
d
s
 
 
 
 
/
/
/
 
a
t
 
t
h
a
t
 
d
e
c
k
,
 
n
o
t
 
a
t
 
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
w
n
 
g
r
o
u
n
d
 
p
l
u
s
 
f
o
u
r
.
 
E
v
e
r
y
 
m
o
v
e
r
 
t
h
a
t
 
 
 
 
/
/
/
 
e
n
t
e
r
s
 
a
 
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
 
i
t
s
 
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
 
t
h
i
s
,
 
s
o
 
t
h
e
 
l
e
v
e
l
 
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
 
 
 
 
/
/
/
 
t
h
e
 
Z
 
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
t
_
h
e
i
g
h
t
`
]
 
g
i
v
e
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
_
l
e
v
e
l
_
o
n
_
d
e
c
k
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
l
e
v
e
l
:
 
u
8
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
,
 
 
 
 
 
 
 
 
d
e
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
i
1
6
>
,
 
 
 
 
)
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
d
e
c
k
.
f
i
l
t
e
r
(
|
_
|
 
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
>
 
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
_
l
e
v
e
l
(
d
e
c
k
 
a
s
 
u
8
,
 
f
a
l
s
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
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
_
l
e
v
e
l
(
c
e
l
l
_
l
e
v
e
l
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
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
S
e
t
L
o
c
a
t
i
o
n
 
o
f
 
`
c
o
o
r
d
`
 
(
[
`
S
e
l
f
:
:
p
u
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
]
)
 
w
i
t
h
 
t
h
e
 
l
e
v
e
l
 
i
t
s
 
Z
 
 
 
 
/
/
/
 
g
i
v
e
s
 
i
n
 
w
h
o
l
e
 
l
e
v
e
l
s
:
 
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
 
z
e
r
o
 
L
o
c
a
t
i
o
n
 
a
n
d
 
a
 
r
e
v
e
a
l
 
 
 
 
/
/
/
 
a
t
 
a
 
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
_
w
i
t
h
_
l
e
v
e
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
o
o
r
d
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
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
u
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
c
o
o
r
d
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
z
 
=
 
(
c
o
o
r
d
.
z
 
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
 
a
s
 
u
8
;
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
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
 
m
o
v
e
d
 
t
o
 
`
c
o
o
r
d
`
 
a
s
 
[
`
S
e
l
f
:
:
p
u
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
_
w
i
t
h
_
l
e
v
e
l
`
]
 
 
 
 
/
/
/
 
m
o
v
e
s
 
i
t
:
 
a
n
 
U
n
l
i
m
b
o
'
s
 
r
e
q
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
 
t
h
e
 
r
e
v
e
a
l
 
s
t
o
r
e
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
_
w
i
t
h
_
l
e
v
e
l
(
m
u
t
 
s
e
l
f
,
 
c
o
o
r
d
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
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
u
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
_
w
i
t
h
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
;
 
 
 
 
 
 
 
 
s
e
l
f
 
 
 
 
}
 
 
 
 
/
/
/
 
T
a
k
e
 
`
o
w
n
e
r
`
'
s
 
l
e
v
e
l
:
 
a
 
s
p
a
w
n
 
l
a
u
n
c
h
e
d
 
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
 
 
 
 
/
/
/
 
o
w
n
e
r
'
s
 
l
e
v
e
l
 
w
h
i
l
e
 
i
t
 
f
l
i
e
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
 
c
o
p
y
_
l
e
v
e
l
_
f
r
o
m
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
w
n
e
r
:
 
&
P
o
s
i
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
z
 
=
 
o
w
n
e
r
.
z
;
 
 
 
 
}
 
 
 
 
/
/
/
 
T
a
k
e
 
`
o
t
h
e
r
`
 
a
s
 
t
h
e
 
w
h
o
l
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
 
i
t
s
 
l
e
v
e
l
 
a
n
d
 
e
x
a
c
t
 
Z
 
i
n
c
l
u
d
e
d
:
 
a
n
 
 
 
 
/
/
/
 
U
n
l
i
m
b
o
'
s
 
S
e
t
L
o
c
a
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
v
e
a
l
e
d
 
o
b
j
e
c
t
 
(
v
t
+
0
x
1
B
4
 
a
t
 
`
0
x
0
0
5
F
4
F
A
8
`
)
,
 
 
 
 
/
/
/
 
a
n
 
O
p
e
n
T
o
p
p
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
i
d
e
r
s
 
t
a
k
i
n
g
 
i
t
s
 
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
0
x
0
0
7
1
0
4
F
0
`
)
,
 
a
n
d
 
 
 
 
/
/
/
 
W
a
l
k
 
p
u
t
t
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
 
L
o
c
a
t
i
o
n
 
i
t
s
 
s
t
a
g
e
d
 
b
o
u
n
d
a
r
y
 
s
t
e
p
 
r
e
p
l
a
c
e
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
 
c
o
p
y
_
f
r
o
m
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
t
h
e
r
:
 
P
o
s
i
t
i
o
n
)
 
{
 
 
 
 
 
 
 
 
*
s
e
l
f
 
=
 
o
t
h
e
r
;
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
f
i
x
t
u
r
e
'
s
 
c
e
l
l
 
X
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
&
m
u
t
 
s
e
l
f
,
 
r
x
:
 
u
1
6
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
x
 
=
 
r
x
;
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
f
i
x
t
u
r
e
'
s
 
c
e
l
l
 
Y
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
&
m
u
t
 
s
e
l
f
,
 
r
y
:
 
u
1
6
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
y
 
=
 
r
y
;
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
f
i
x
t
u
r
e
'
s
 
l
e
v
e
l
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
&
m
u
t
 
s
e
l
f
,
 
z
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
z
 
=
 
z
;
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
f
i
x
t
u
r
e
'
s
 
e
x
a
c
t
 
Z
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
e
x
a
c
t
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
 
e
x
a
c
t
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
:
 
O
p
t
i
o
n
<
i
3
2
>
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
e
x
a
c
t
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
 
=
 
e
x
a
c
t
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
;
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
f
i
x
t
u
r
e
'
s
 
s
u
b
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
 
X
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
u
b
_
x
:
 
S
i
m
F
i
x
e
d
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
b
_
x
 
=
 
s
u
b
_
x
;
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
f
i
x
t
u
r
e
'
s
 
s
u
b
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
 
Y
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
u
b
_
y
:
 
S
i
m
F
i
x
e
d
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
b
_
y
 
=
 
s
u
b
_
y
;
 
 
 
 
}
}
i
m
p
l
 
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
 
{
 
 
 
 
/
/
/
 
O
b
j
e
c
t
+
1
C
4
,
 
O
b
j
e
c
t
5
F
6
A
1
0
:
 
q
u
e
r
y
 
v
i
r
t
u
a
l
+
4
C
 
w
i
t
h
 
a
 
n
u
l
l
 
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
 
i
t
s
 
X
Y
 
t
o
 
s
i
g
n
e
d
 
c
e
l
l
 
w
o
r
d
s
,
 
t
h
e
n
 
p
e
r
f
o
r
m
 
o
n
e
 
M
a
p
5
6
5
7
A
0
 
 
 
 
/
/
/
 
l
o
o
k
u
p
.
 
A
 
F
o
o
t
 
t
h
e
r
e
f
o
r
e
 
u
s
e
s
 
i
t
s
 
t
u
b
e
 
e
x
i
t
 
o
r
 
p
a
i
d
 
h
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
 
F
o
o
t
4
D
B
D
F
0
;
 
t
h
i
s
 
i
s
 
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
 
p
h
y
s
i
c
a
l
 
O
b
j
e
c
t
+
1
B
C
 
b
e
l
o
w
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
 
G
7
3
0
D
6
0
 
c
a
l
l
e
r
s
:
 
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
a
r
e
a
_
g
u
a
r
d
.
j
s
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
 
o
b
j
e
c
t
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
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
i
d
:
 
u
6
4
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
i
1
6
,
 
i
1
6
)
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
 
c
e
l
l
 
=
 
s
e
l
f
.
o
b
j
e
c
t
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
i
d
,
 
r
u
l
e
s
)
?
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
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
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
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
k
_
o
r
(
"
O
b
j
e
c
t
 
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
-
c
e
l
l
 
q
u
e
r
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
 
n
a
t
i
v
e
 
m
a
p
"
)
?
;
 
 
 
 
 
 
 
 
O
k
(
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
e
l
l
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
s
a
m
e
 
O
b
j
e
c
t
+
1
C
4
 
l
o
o
k
u
p
 
w
h
e
n
 
t
h
e
 
c
a
l
l
e
r
 
r
e
t
a
i
n
s
 
i
t
s
 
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
 
P
a
t
r
o
l
'
s
 
p
o
s
t
 
a
n
d
 
r
e
t
u
r
n
-
l
e
g
 
i
n
p
u
t
s
 
m
u
s
t
 
k
e
e
p
 
t
h
i
s
 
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
 
a
c
r
o
s
s
 
 
 
 
/
/
/
 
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
 
b
r
i
d
g
e
,
 
a
r
c
h
i
v
e
 
a
n
d
 
z
o
n
e
-
c
o
s
t
 
q
u
e
r
i
e
s
 
w
h
i
c
h
 
c
a
n
 
m
o
v
e
 
D
u
m
m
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
 
o
b
j
e
c
t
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
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
i
d
:
 
u
6
4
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
 
=
 
s
e
l
f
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
i
d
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
?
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
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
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
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
k
_
o
r
(
"
O
b
j
e
c
t
 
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
-
c
e
l
l
 
q
u
e
r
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
 
n
a
t
i
v
e
 
m
a
p
"
)
?
;
 
 
 
 
 
 
 
 
O
k
(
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
l
o
o
k
u
p
(
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
&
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
c
a
n
o
n
i
c
a
l
(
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
 
 
 
 
}
 
 
 
 
/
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
:
:
S
e
t
Z
5
F
6
0
6
0
 
w
r
i
t
e
s
 
o
n
l
y
 
O
b
j
e
c
t
+
A
4
.
 
A
 
m
a
r
k
e
d
 
o
w
n
e
r
 
r
u
n
s
 
 
 
 
/
/
/
 
v
i
r
t
u
a
l
 
M
a
r
k
(
R
E
M
O
V
E
)
,
 
s
t
o
r
e
s
 
Z
 
a
t
5
F
6
0
7
A
,
 
t
h
e
n
 
M
a
r
k
(
P
U
T
)
.
 
T
h
e
 
u
n
m
a
r
k
e
d
 
 
 
 
/
/
/
 
l
e
a
f
5
F
6
0
9
2
 
s
t
o
r
e
s
 
Z
 
d
i
r
e
c
t
l
y
;
 
i
t
 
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
 
O
p
e
n
T
o
p
p
e
d
 
r
i
d
e
r
s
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
 
n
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
j
u
m
p
j
e
t
_
s
t
a
t
e
s
.
p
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
z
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
d
:
 
u
6
4
,
 
 
 
 
 
 
 
 
z
:
 
i
3
2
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
 
 
 
 
 
 
 
 
r
e
g
i
s
t
r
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
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
a
r
k
e
d
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
i
d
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
S
e
t
Z
 
o
w
n
e
r
 
e
x
i
s
t
s
"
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
c
e
l
l
_
m
a
r
k
e
d
(
)
;
 
 
 
 
 
 
 
 
i
f
 
m
a
r
k
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
o
t
_
m
a
r
k
_
r
e
m
o
v
e
(
i
d
,
 
r
u
l
e
s
,
 
r
e
g
i
s
t
r
y
,
 
e
f
f
e
c
t
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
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
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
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
p
o
s
i
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
p
u
t
_
z
(
z
)
;
 
 
 
 
 
 
 
 
i
f
 
m
a
r
k
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
o
t
_
m
a
r
k
_
p
u
t
(
i
d
,
 
r
u
l
e
s
,
 
r
e
g
i
s
t
r
y
,
 
e
f
f
e
c
t
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
M
a
p
5
7
8
0
8
0
 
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
a
l
l
e
r
'
s
 
q
u
e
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
.
 
I
n
p
u
t
 
q
u
e
r
i
e
s
 
i
s
o
l
a
t
e
 
D
u
m
m
y
;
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
 
c
a
l
l
b
a
c
k
s
 
u
s
e
 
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
 
r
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
 
a
n
d
 
i
t
s
 
l
o
o
k
u
p
 
o
r
d
e
r
.
pub fn query_ground_height(cells: &NativeCellQuery<'_>, point: DriveCoord) -> Result<i32, String> {
 
 
 
 
l
e
t
 
c
e
l
l
 
=
 
c
e
l
l
s
.
l
o
o
k
u
p
_
w
o
r
l
d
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
;
 
 
 
 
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
i
n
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
s
,
 
c
e
l
l
,
 
p
o
i
n
t
)
}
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
i
n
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
s
:
 
&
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
,
 
 
 
 
c
e
l
l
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
,
 
 
 
 
p
o
i
n
t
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
) -> i32 {
 
 
 
 
l
e
t
 
(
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
)
 
=
 
c
e
l
l
s
.
g
r
o
u
n
d
_
f
i
e
l
d
s
(
c
e
l
l
)
;
    ground_height_leptons(level, slope, point.x, point.y)
        .map_err(|error| format!("native ground query: {error:?}"))
}
/
/
/
 
S
u
r
f
a
c
e
 
Z
 
i
n
 
l
e
p
t
o
n
s
 
f
o
r
 
a
 
c
a
l
l
e
r
 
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
 
k
n
o
w
s
 
i
t
s
 
l
a
y
e
r
.
 
K
e
e
p
 
t
h
e
/
/
/
 
M
a
p
5
7
8
0
8
0
 
l
o
o
k
u
p
 
a
n
d
 
i
t
s
 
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
 
e
v
e
n
 
o
n
 
a
 
c
o
r
r
e
c
t
e
d
 
b
r
i
d
g
e
.
///
/// The ground is a height and never a failure (see [`query_ground_height`]),
/// so this answers a Z for every cell too.
p
u
b
 
f
n
 
q
u
e
r
y
_
s
u
r
f
a
c
e
_
z
(
 
 
 
 
c
e
l
l
s
:
 
&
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
,
 
 
 
 
p
o
i
n
t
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
) -> i32 {
 
 
 
 
l
e
t
 
c
e
l
l
 
=
 
c
e
l
l
s
.
l
o
o
k
u
p
_
w
o
r
l
d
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
;
 
 
 
 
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
_
z
(
c
e
l
l
s
.
t
e
r
r
a
i
n
(
)
,
 
c
e
l
l
)
 
{
        return deck;
 
 
 
 
}
    let ground = ground_height_in_cell(cells, cell, point);
    z_at_height(ground, 0, on_bridge)
}
/
/
/
 
D
e
c
k
 
Z
 
f
o
r
 
a
 
c
a
l
l
e
r
 
t
h
a
t
 
s
a
m
p
l
e
s
 
g
r
o
u
n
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
 
s
e
p
a
r
a
t
e
 
b
r
i
d
g
e
 
l
o
o
k
u
p
/
/
/
 
(
e
.
g
.
 
F
o
o
t
C
l
a
s
s
 
c
l
i
c
k
 
i
n
p
u
t
 
a
t
 
0
x
0
0
4
D
E
2
4
2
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
 
d
e
c
k
_
s
u
r
f
a
c
e
_
z
(
 
 
 
 
c
e
l
l
s
:
 
&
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
,
 
 
 
 
c
e
l
l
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
,
 
 
 
 
g
r
o
u
n
d
:
 
i
3
2
,
)
 
-
>
 
i
3
2
 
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
_
z
(
c
e
l
l
s
.
t
e
r
r
a
i
n
(
)
,
 
c
e
l
l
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
 
z
_
a
t
_
h
e
i
g
h
t
(
g
r
o
u
n
d
,
 
0
,
 
t
r
u
e
)
)
}
/
/
/
 
O
b
j
e
c
t
+
1
B
C
 
r
e
c
e
i
v
e
r
5
F
6
9
6
0
 
p
e
r
f
o
r
m
s
 
t
w
o
 
M
a
p
5
6
5
7
3
0
 
l
o
o
k
u
p
s
 
f
r
o
m
 
p
h
y
s
i
c
a
l
/
/
/
 
O
b
j
e
c
t
+
9
C
.
 
T
h
e
 
f
i
r
s
t
 
l
o
o
k
u
p
 
i
s
 
o
b
s
e
r
v
a
b
l
e
 
w
h
e
n
 
i
t
 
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
;
/
/
/
 
t
h
e
 
s
e
c
o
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
 
r
e
t
a
i
n
e
d
 
b
y
 
t
h
e
 
c
a
l
l
e
r
.
p
u
b
 
f
n
 
q
u
e
r
y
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
(
c
e
l
l
s
:
 
&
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
,
 
p
h
y
s
i
c
a
l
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
)
 
-
>
 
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
 
{
 
 
 
 
l
e
t
 
_
 
=
 
c
e
l
l
s
.
l
o
o
k
u
p
_
w
o
r
l
d
(
p
h
y
s
i
c
a
l
.
x
,
 
p
h
y
s
i
c
a
l
.
y
)
;
 
 
 
 
c
e
l
l
s
.
l
o
o
k
u
p
_
w
o
r
l
d
(
p
h
y
s
i
c
a
l
.
x
,
 
p
h
y
s
i
c
a
l
.
y
)
}
/
/
/
 
O
b
j
e
c
t
5
F
5
F
0
0
:
 
s
i
g
n
e
d
 
c
u
r
r
e
n
t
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
 
p
l
u
s
 
f
o
u
r
 
f
o
r
 
O
n
B
r
i
d
g
e
,
 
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
 
t
h
e
 
s
a
m
e
 
O
b
j
e
c
t
+
1
B
C
 
q
u
e
r
y
 
u
s
e
d
 
b
y
 
f
i
r
i
n
g
 
a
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
 
q
u
e
r
y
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
h
e
i
g
h
t
(
 
 
 
 
c
e
l
l
s
:
 
&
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
,
 
 
 
 
p
h
y
s
i
c
a
l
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
)
 
-
>
 
i
3
2
 
{
 
 
 
 
l
e
t
 
c
e
l
l
 
=
 
q
u
e
r
y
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
(
c
e
l
l
s
,
 
p
h
y
s
i
c
a
l
)
;
 
 
 
 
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
 
c
e
l
l
s
.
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
a
t
(
c
e
l
l
)
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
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
;
 
 
 
 
}
 
 
 
 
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
s
.
g
r
o
u
n
d
_
f
i
e
l
d
s
(
c
e
l
l
)
.
0
 
a
s
 
i
8
)
 
+
 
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
 
4
 
}
 
e
l
s
e
 
{
 
0
 
}
}
/
/
/
 
T
e
c
h
n
o
7
0
C
6
2
0
,
 
v
i
r
t
u
a
l
+
2
B
0
:
 
c
o
m
p
a
r
e
 
M
a
p
6
D
6
4
1
0
'
s
 
t
e
r
r
a
i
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
 
t
o
/
/
/
 
O
b
j
e
c
t
4
1
B
E
A
0
'
s
 
c
u
r
r
e
n
t
 
p
a
c
k
e
d
 
c
e
l
l
.
 
B
o
t
h
 
c
o
n
s
u
m
e
 
r
a
w
 
L
o
c
a
t
i
o
n
 
X
Y
;
 
Z
 
i
s
/
/
/
 
i
g
n
o
r
e
d
.
 
C
a
l
l
e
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
'
s
 
o
r
d
e
r
e
d
 
c
a
n
o
n
i
c
a
l
 
D
u
m
m
y
 
l
o
o
k
u
p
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
 
b
o
d
y
/
c
a
l
l
e
r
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
e
r
r
a
i
n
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
d
i
f
f
e
r
s
(
c
e
l
l
s
:
 
&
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
,
 
[
x
,
 
y
]
:
 
[
i
3
2
;
 
2
]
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
 
c
e
l
l
 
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
x
)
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
y
)
)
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
s
i
m
:
:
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
:
:
p
r
o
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
_
t
e
r
r
a
i
n
(
 
 
 
 
 
 
 
 
x
,
 
 
 
 
 
 
 
 
y
,
 
 
 
 
 
 
 
 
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
.
t
e
r
r
a
i
n
(
)
)
,
 
 
 
 
 
 
 
 
|
c
x
,
 
c
y
|
 
c
e
l
l
s
.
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
v
i
e
w
(
c
x
,
 
c
y
)
,
 
 
 
 
)
 
!
=
 
c
e
l
l
}
/
/
/
 
T
h
e
 
t
e
r
r
a
i
n
 
e
x
i
t
 
t
h
a
t
 
t
h
e
 
E
v
e
n
t
 
I
D
L
E
 
(
`
0
x
0
0
4
C
7
5
2
A
.
.
0
x
0
0
4
C
7
5
7
7
`
)
 
a
n
d
/
/
/
 
D
E
P
L
O
Y
 
(
`
0
x
0
0
4
C
7
7
1
9
.
.
0
x
0
0
4
C
7
7
5
C
`
)
 
a
r
m
s
 
s
h
a
r
e
.
 
O
f
f
 
a
 
b
r
i
d
g
e
 
(
`
+
0
x
8
C
`
)
,
 
t
h
e
/
/
/
 
c
e
l
l
 
a
t
 
t
h
e
 
a
c
t
o
r
'
s
 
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
0
x
0
0
5
6
5
7
3
0
`
)
 
i
s
 
f
l
a
t
 
(
s
l
o
p
e
 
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
C
`
/
/
/
 
i
s
 
0
)
 
a
n
d
 
[
`
t
e
r
r
a
i
n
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
d
i
f
f
e
r
s
`
]
 
(
v
t
+
0
x
2
B
0
)
 
f
i
n
d
s
 
i
t
s
 
s
c
r
e
e
n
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
 
i
n
 
a
n
o
t
h
e
r
 
c
e
l
l
:
 
t
h
e
 
e
v
e
n
t
 
t
h
e
n
 
e
n
d
s
 
a
t
 
`
0
x
0
0
4
C
8
1
0
9
`
 
w
i
t
h
 
n
o
/
/
/
 
e
f
f
e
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
 
e
v
e
n
t
_
h
i
d
d
e
n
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
s
i
m
:
 
&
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
 
i
d
:
 
u
6
4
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
 
(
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
,
 
S
o
m
e
(
a
c
t
o
r
)
)
 
=
 
(
 
 
 
 
 
 
 
 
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
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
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
 
f
a
l
s
e
;
 
 
 
 
}
;
 
 
 
 
i
f
 
a
c
t
o
r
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
 
c
e
l
l
s
 
=
 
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
c
a
n
o
n
i
c
a
l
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
 
[
x
,
 
y
]
 
=
 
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
a
c
t
o
r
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
 
 
 
 
c
e
l
l
s
.
g
r
o
u
n
d
_
f
i
e
l
d
s
(
c
e
l
l
s
.
l
o
o
k
u
p
_
w
o
r
l
d
(
x
,
 
y
)
)
.
1
 
=
=
 
0
 
 
 
 
 
 
 
 
&
&
 
t
e
r
r
a
i
n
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
d
i
f
f
e
r
s
(
&
c
e
l
l
s
,
 
[
x
,
 
y
]
)
}
/
/
/
 
F
o
o
t
+
B
C
4
D
D
C
4
0
(
f
a
l
s
e
)
 
-
>
 
O
b
j
e
c
t
5
F
6
A
7
0
.
 
T
h
e
 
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
 
b
e
 
a
/
/
/
 
p
a
i
d
 
h
e
a
d
;
 
s
o
u
r
c
e
 
b
r
i
d
g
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
 
t
h
e
 
c
a
c
h
e
d
 
p
a
t
h
 
l
a
y
e
r
.
/
/
/
 
B
o
t
h
 
g
r
o
u
n
d
 
s
a
m
p
l
e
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
e
 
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
-
c
e
l
l
 
l
o
o
k
u
p
.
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
b
y
t
e
 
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
n
s
u
m
e
r
-
s
e
a
m
 
r
e
c
e
i
p
t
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
3
1
2
/
3
1
3
 
a
n
d
/
/
/
 
T
u
b
e
/
D
u
m
m
y
 
o
r
d
e
r
i
n
g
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
f
o
o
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
a
y
e
r
.
{
j
s
o
n
,
m
d
}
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
v
i
g
a
t
i
o
n
_
s
h
o
u
l
d
_
b
e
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
(
 
 
 
 
c
e
l
l
s
:
 
&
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
 
 
 
 
c
u
r
r
e
n
t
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
 
 
 
 
i
n
_
t
u
b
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
 
 
 
 
i
f
 
i
n
_
t
u
b
e
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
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
 
h
e
a
d
_
c
e
l
l
 
=
 
c
e
l
l
s
.
l
o
o
k
u
p
_
w
o
r
l
d
(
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
x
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
.
y
)
;
    let head_ground = ground_height_in_cell(cells, head_cell, navigation);
 
 
 
 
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
 
c
e
l
l
s
.
l
o
o
k
u
p
_
w
o
r
l
d
(
c
u
r
r
e
n
t
.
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
y
)
;
    let current_ground = ground_height_in_cell(cells, current_cell, current);
 
 
 
 
i
f
 
!
o
n
_
b
r
i
d
g
e
 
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
s
u
b
(
h
e
a
d
_
g
r
o
u
n
d
)
 
>
 
3
 
*
 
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
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
c
e
l
l
s
.
f
l
a
g
s
(
c
e
l
l
s
.
l
o
o
k
u
p
_
w
o
r
l
d
(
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
x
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
.
y
)
)
 
&
 
0
x
1
0
0
 
!
=
 
0
)
;
 
 
 
 
}
 
 
 
 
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
 
&
&
 
h
e
a
d
_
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
s
u
b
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
r
o
u
n
d
)
 
>
 
3
 
*
 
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
 
{
 
 
 
 
 
 
 
 
/
/
 
O
b
j
e
c
t
5
F
6
A
7
0
'
s
 
g
r
o
u
n
d
 
r
i
s
e
 
a
l
s
o
 
f
i
r
e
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
 
c
e
l
l
s
 
o
f
 
a
 
f
l
a
t
 
 
 
 
 
 
 
 
/
/
 
s
p
a
n
 
o
v
e
r
 
a
 
d
e
p
r
e
s
s
i
o
n
.
 
K
e
e
p
 
t
h
e
 
d
e
c
k
 
l
a
y
e
r
 
f
o
r
 
a
 
c
o
r
r
e
c
t
e
d
 
s
p
a
n
.
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
O
k
(
a
d
j
a
c
e
n
t
_
m
a
t
c
h
i
n
g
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
s
(
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
s
,
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
a
d
_
c
e
l
l
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
}
 
 
 
 
O
k
(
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
}
f
n
 
a
d
j
a
c
e
n
t
_
m
a
t
c
h
i
n
g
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
s
(
 
 
 
 
c
e
l
l
s
:
 
&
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
,
 
 
 
 
c
u
r
r
e
n
t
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
,
 
 
 
 
h
e
a
d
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
,
)
 
-
>
 
b
o
o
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
S
T
R
U
C
T
U
R
A
L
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
e
l
l
s
.
t
e
r
r
a
i
n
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
d
e
c
k
 
=
 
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
a
t
(
c
u
r
r
e
n
t
)
;
 
 
 
 
l
e
t
 
h
e
a
d
_
d
e
c
k
 
=
 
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
a
t
(
h
e
a
d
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
d
e
c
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
 
&
&
 
h
e
a
d
_
d
e
c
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
m
a
t
c
h
e
s
!
(
 
 
 
 
 
 
 
 
(
c
u
r
r
e
n
t
,
 
h
e
a
d
)
,
 
 
 
 
 
 
 
 
(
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
_
)
,
 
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
_
)
)
 
 
 
 
)
 
|
|
 
c
e
l
l
s
.
f
l
a
g
s
(
c
u
r
r
e
n
t
)
 
&
 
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
S
T
R
U
C
T
U
R
A
L
 
=
=
 
0
 
 
 
 
 
 
 
 
|
|
 
c
e
l
l
s
.
f
l
a
g
s
(
h
e
a
d
)
 
&
 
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
S
T
R
U
C
T
U
R
A
L
 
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
c
o
o
r
d
(
c
u
r
r
e
n
t
)
;
 
 
 
 
l
e
t
 
(
h
x
,
 
h
y
)
 
=
 
c
e
l
l
s
.
c
o
o
r
d
(
h
e
a
d
)
;
 
 
 
 
l
e
t
 
s
t
o
c
k
_
d
e
c
k
 
=
 
|
c
e
l
l
|
 
{
 
 
 
 
 
 
 
 
i
1
6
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
s
.
g
r
o
u
n
d
_
f
i
e
l
d
s
(
c
e
l
l
)
.
0
 
a
s
 
i
8
)
 
 
 
 
 
 
 
 
 
 
 
 
+
 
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
V
E
L
S
 
a
s
 
i
1
6
 
 
 
 
}
;
 
 
 
 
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
h
x
)
.
m
a
x
(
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
h
y
)
)
 
=
=
 
1
 
 
 
 
 
 
 
 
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
o
c
k
_
d
e
c
k
(
c
u
r
r
e
n
t
)
)
 
 
 
 
 
 
 
 
 
 
 
 
=
=
 
h
e
a
d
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
o
c
k
_
d
e
c
k
(
h
e
a
d
)
)
}
/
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
 
X
Y
 
o
f
 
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
+
0
x
9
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
e
l
l
 
a
n
d
 
s
u
b
-
c
e
l
l
 
[
`
P
o
s
i
t
i
o
n
:
:
p
u
t
_
w
o
r
l
d
_
x
y
`
]
 
s
t
o
r
e
s
.
p
u
b
 
f
n
 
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
p
o
s
i
t
i
o
n
:
 
&
P
o
s
i
t
i
o
n
)
 
-
>
 
[
i
3
2
;
 
2
]
 
{
 
 
 
 
[
 
 
 
 
 
 
 
 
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
p
o
s
i
t
i
o
n
.
r
x
(
)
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
u
b
_
x
(
)
.
t
o
_
n
u
m
:
:
<
i
3
2
>
(
)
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
p
o
s
i
t
i
o
n
.
r
y
(
)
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
u
b
_
y
(
)
.
t
o
_
n
u
m
:
:
<
i
3
2
>
(
)
)
,
 
 
 
 
]
}
/
/
/
 
`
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
S
e
t
L
o
c
a
t
i
o
n
`
 
(
v
t
+
0
x
1
B
4
 
=
 
`
0
x
0
0
4
D
B
8
1
0
`
)
:
 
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
 
b
e
c
o
m
e
s
/
/
/
 
`
c
o
o
r
d
`
 
(
[
`
p
u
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
]
)
 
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
 
i
t
 
c
h
a
n
g
e
d
,
 
t
h
e
n
,
 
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
 
(
`
0
x
0
0
4
D
B
8
1
9
.
.
0
x
0
0
4
D
B
8
3
D
`
)
,
 
a
n
 
`
O
p
e
n
T
o
p
p
e
d
=
`
 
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
i
d
e
r
s
/
/
/
 
t
a
k
e
 
i
t
 
(
`
0
x
0
0
4
D
B
8
7
0
.
.
0
x
0
0
4
D
B
8
8
A
`
 
-
>
 
`
0
x
0
0
7
1
0
4
F
0
`
,
/
/
/
 
[
`
o
p
e
n
_
t
o
p
p
e
d
_
r
i
d
e
r
s
_
f
o
l
l
o
w
`
]
)
.
 
D
r
i
v
e
,
 
S
h
i
p
,
 
W
a
l
k
,
 
H
o
v
e
r
,
 
J
u
m
p
j
e
t
,
 
t
h
e
/
/
/
 
t
u
b
e
,
 
F
l
y
 
c
r
a
s
h
 
f
a
l
l
 
a
n
d
 
U
n
i
t
 
s
i
n
k
i
n
g
 
m
o
v
e
 
a
 
F
o
o
t
 
t
h
r
o
u
g
h
 
i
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
 
i
t
s
 
u
n
m
a
r
k
e
d
 
a
r
m
;
 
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
f
o
o
t
_
s
e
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
_
m
a
r
k
e
d
`
]
 
a
d
d
s
/
/
/
 
t
h
e
 
m
a
r
k
e
d
 
o
n
e
 
(
`
0
x
0
0
4
D
B
8
3
F
.
.
0
x
0
0
4
D
B
8
6
6
`
,
 
M
a
r
k
(
U
P
)
,
/
/
/
 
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
L
o
c
a
t
i
o
n
`
,
 
M
a
r
k
(
D
O
W
N
)
 
w
h
i
l
e
 
`
+
0
x
7
4
`
 
i
s
 
s
e
t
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
/
/
/
 
C
h
r
o
n
o
s
p
h
e
r
e
'
s
 
w
a
r
p
-
i
n
,
 
a
 
h
u
l
l
 
i
t
s
 
P
o
s
t
W
a
r
p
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
 
s
a
n
k
 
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
 
R
o
c
k
e
t
 
P
r
o
c
e
s
s
 
m
o
v
e
 
(
`
0
x
0
0
6
6
2
2
C
0
`
)
 
r
e
a
c
h
.
 
E
v
e
r
y
/
/
/
 
o
t
h
e
r
 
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
 
a
 
R
u
s
t
 
c
a
l
l
e
r
 
p
o
r
t
s
 
r
u
n
s
 
i
t
 
u
n
m
a
r
k
e
d
:
 
D
r
i
v
e
,
/
/
/
 
H
o
v
e
r
 
a
n
d
 
W
a
l
k
 
M
a
r
k
(
U
P
)
 
f
i
r
s
t
 
o
n
 
a
 
c
e
l
l
 
c
h
a
n
g
e
 
(
`
0
x
0
0
4
B
2
0
7
1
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
1
4
8
E
3
`
,
 
`
0
x
0
0
7
5
B
D
7
D
`
,
 
`
0
x
0
0
7
5
C
1
1
E
`
)
 
a
n
d
 
D
r
i
v
e
 
a
n
d
 
H
o
v
e
r
 
c
l
e
a
r
/
/
/
 
`
+
0
x
7
4
`
 
a
r
o
u
n
d
 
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
 
(
`
0
x
0
0
4
B
2
0
9
F
`
,
 
`
0
x
0
0
5
1
4
9
F
7
`
)
;
 
J
u
m
p
j
e
t
 
c
l
e
a
r
s
/
/
/
 
`
+
0
x
7
4
`
 
a
r
o
u
n
d
 
i
t
 
(
`
0
x
0
0
5
4
C
1
8
9
.
.
0
x
0
0
5
4
C
1
A
3
`
)
 
o
r
 
M
a
r
k
(
U
P
)
s
 
f
i
r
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
5
4
C
8
2
0
`
,
 
`
0
x
0
0
5
4
C
B
E
1
`
)
;
 
a
 
t
u
b
e
 
m
o
v
e
r
 
i
s
 
o
u
t
 
o
f
 
t
h
e
 
l
i
s
t
s
 
u
n
t
i
l
 
i
t
s
/
/
/
 
e
x
i
t
'
s
 
M
a
r
k
(
D
O
W
N
)
;
 
t
h
e
 
F
l
y
 
c
r
a
s
h
 
f
a
l
l
 
M
a
r
k
(
U
P
)
s
 
f
i
r
s
t
 
(
`
0
x
0
0
4
C
D
7
6
6
`
)
;
/
/
/
 
a
n
d
 
a
 
s
i
n
k
i
n
g
 
U
n
i
t
 
w
a
s
 
u
n
m
a
r
k
e
d
 
b
y
 
i
t
s
 
f
a
t
a
l
 
r
e
c
e
i
v
e
r
 
(
`
0
x
0
0
7
3
7
F
7
A
`
)
/
/
/
 
b
e
f
o
r
e
 
U
n
i
t
 
A
I
'
s
 
c
a
l
l
 
(
`
0
x
0
0
7
3
6
4
E
3
`
)
.
/
/
/
 
T
h
e
 
J
u
m
p
j
e
t
 
r
e
p
l
a
y
 
a
l
s
o
 
s
e
t
s
 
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
 
i
t
 
M
a
r
k
(
U
P
)
s
 
f
r
o
m
 
w
h
i
l
e
 
m
a
r
k
e
d
,
/
/
/
 
w
h
i
c
h
 
m
o
v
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
l
y
 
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
P
a
r
a
d
r
o
p
`
 
c
a
l
l
s
 
i
t
 
o
n
 
t
h
e
/
/
/
 
o
b
j
e
c
t
 
U
n
l
i
m
b
o
 
j
u
s
t
 
m
a
r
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
 
s
a
m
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
e
 
(
`
0
x
0
0
5
F
5
A
3
D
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
F
5
A
5
0
`
)
;
 
V
E
R
A
'
s
 
R
e
v
e
a
l
 
c
o
m
m
i
t
s
 
t
h
e
 
d
r
o
p
 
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
 
i
n
s
t
e
a
d
,
 
w
h
i
c
h
/
/
/
 
s
k
i
p
s
 
a
 
P
i
c
k
_
U
p
/
P
l
a
c
e
_
D
o
w
n
 
p
a
i
r
 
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
 
t
h
e
 
l
i
s
t
 
o
r
d
e
r
 
a
s
 
i
t
 
w
a
s
,
 
a
n
d
/
/
/
 
i
t
s
 
t
w
o
 
R
e
c
a
l
c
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
 
e
v
e
r
y
 
p
a
r
a
d
r
o
p
.
 
E
f
f
e
c
t
:
 
n
o
n
e
 
o
n
 
t
h
e
 
l
i
s
t
s
.
 
R
i
s
k
:
/
/
/
 
a
 
n
e
w
 
c
a
l
l
e
r
 
t
h
a
t
 
s
e
t
s
 
a
 
m
a
r
k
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
 
L
o
c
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
 
R
E
S
I
D
U
A
L
:
 
t
h
e
 
c
h
a
n
g
e
 
t
e
s
t
 
r
e
a
d
s
 
[
`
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
c
o
o
r
d
`
]
,
 
w
h
o
s
e
 
Z
 
i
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
r
e
d
 
l
e
v
e
l
 
w
h
e
n
 
n
o
 
e
x
a
c
t
 
Z
 
i
s
 
k
e
p
t
 
(
a
 
m
i
s
s
i
l
e
 
o
r
 
a
 
t
u
b
e
 
o
w
n
e
r
)
.
/
/
/
 
O
n
l
y
 
t
h
e
 
r
i
d
e
r
 
c
o
p
y
 
d
e
p
e
n
d
s
 
o
n
 
i
t
;
 
a
n
/
/
/
 
e
x
t
r
a
 
c
o
p
y
 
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
,
 
a
n
d
 
a
 
Z
-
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
t
 
m
i
s
s
e
s
 
l
e
a
v
e
s
 
r
i
d
e
r
s
/
/
/
 
a
t
 
t
h
e
 
o
l
d
 
Z
.
/
/
/
/
/
/
 
[
`
o
p
e
n
_
t
o
p
p
e
d
_
r
i
d
e
r
s
_
f
o
l
l
o
w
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
s
i
m
:
:
p
a
s
s
e
n
g
e
r
:
:
o
p
e
n
_
t
o
p
p
e
d
_
r
i
d
e
r
s
_
f
o
l
l
o
w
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
o
o
t
_
s
e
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
 
 
 
 
e
n
t
i
t
i
e
s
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
:
:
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
,
 
 
 
 
i
d
:
 
u
6
4
,
 
 
 
 
c
o
o
r
d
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
 
 
 
 
i
n
t
e
r
n
e
r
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
,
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
e
n
t
i
t
y
)
 
=
 
e
n
t
i
t
i
e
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
 
c
h
a
n
g
e
d
 
=
 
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
c
o
o
r
d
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
 
!
=
 
c
o
o
r
d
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
p
u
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
c
o
o
r
d
)
;
 
 
 
 
i
f
 
c
h
a
n
g
e
d
 
{
 
 
 
 
 
 
 
 
/
/
 
A
r
e
s
 
3
.
0
 
F
o
o
t
C
l
a
s
s
_
S
e
t
L
o
c
a
t
i
o
n
_
P
a
r
a
s
i
t
e
 
(
1
0
0
5
C
A
5
0
,
 
h
o
o
k
 
0
x
4
D
B
8
7
E
)
,
 
 
 
 
 
 
 
 
/
/
 
a
h
e
a
d
 
o
f
 
t
h
e
 
r
i
d
e
r
s
:
 
t
h
e
 
p
a
r
a
s
i
t
e
 
e
a
t
i
n
g
 
t
h
i
s
 
F
o
o
t
 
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
 
o
w
n
 
S
e
t
L
o
c
a
t
i
o
n
.
 
 
 
 
 
 
 
 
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
e
a
t
e
r
)
 
=
 
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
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
c
t
i
m
|
 
v
i
c
t
i
m
.
p
a
r
a
s
i
t
e
.
e
a
t
e
r
(
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
o
t
_
s
e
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
e
n
t
i
t
i
e
s
,
 
e
a
t
e
r
,
 
c
o
o
r
d
,
 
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
;
 
 
 
 
 
 
 
 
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
p
a
s
s
e
n
g
e
r
:
:
o
p
e
n
_
t
o
p
p
e
d
_
r
i
d
e
r
s
_
f
o
l
l
o
w
(
e
n
t
i
t
i
e
s
,
 
i
d
,
 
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
;
 
 
 
 
}
}
/
/
/
 
R
e
a
d
 
r
e
t
a
i
n
e
d
 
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
 
r
e
s
a
m
p
l
i
n
g
 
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
.
/
/
/
 
L
e
g
a
c
y
 
p
o
s
i
t
i
o
n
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
 
e
x
a
c
t
 
Z
 
u
s
e
 
t
h
e
i
r
 
s
t
o
r
e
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
 
u
n
t
i
l
 
a
/
/
/
 
r
e
a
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
 
w
r
i
t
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
 
r
a
w
 
l
e
p
t
o
n
s
.
 
T
h
a
t
 
l
e
v
e
l
 
o
m
i
t
s
 
t
h
e
 
s
l
o
p
e
,
 
a
/
/
/
 
H
o
v
e
r
 
o
r
 
A
i
r
 
h
e
i
g
h
t
 
a
n
d
 
a
 
p
a
r
a
c
h
u
t
e
'
s
 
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
 
r
e
a
d
e
r
 
o
f
 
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
 
Z
 
a
s
k
s
 
[
`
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
]
 
o
r
 
[
`
o
b
j
e
c
t
_
g
e
t
_
c
o
o
r
d
s
`
]
 
i
n
s
t
e
a
d
.
p
u
b
 
f
n
 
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
c
o
o
r
d
(
p
o
s
i
t
i
o
n
:
 
&
P
o
s
i
t
i
o
n
)
 
-
>
 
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
 
 
 
 
l
e
t
 
[
x
,
 
y
]
 
=
 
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
:
 
p
o
s
i
t
i
o
n
.
e
x
a
c
t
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
p
o
s
i
t
i
o
n
.
z
(
)
 
a
s
 
i
8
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
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
}
}
/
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
 
G
e
t
C
o
o
r
d
s
 
Z
 
(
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
4
8
,
 
O
b
j
e
c
t
+
0
x
A
4
)
 
o
f
 
a
n
y
 
o
b
j
e
c
t
:
 
t
h
e
/
/
/
 
o
n
e
 
a
n
s
w
e
r
 
t
o
 
"
h
o
w
 
h
i
g
h
 
i
s
 
t
h
i
s
 
o
b
j
e
c
t
"
.
 
A
n
 
e
x
a
c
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
 
a
 
n
a
t
i
v
e
/
/
/
 
w
r
i
t
e
r
 
r
e
t
a
i
n
e
d
 
i
s
 
a
l
r
e
a
d
y
 
t
o
t
a
l
 
w
o
r
l
d
 
Z
.
 
A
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
o
u
t
 
o
n
e
 
s
t
a
n
d
s
 
o
n
/
/
/
 
i
t
s
 
g
r
o
u
n
d
 
(
[
`
o
b
j
e
c
t
_
g
r
o
u
n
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
`
]
)
:
 
e
v
e
r
y
 
R
e
v
e
a
l
 
c
o
m
m
i
t
s
 
a
n
 
e
x
a
c
t
 
Z
/
/
/
 
(
`
u
n
l
i
m
b
o
_
z
`
)
 
e
x
c
e
p
t
 
a
 
t
u
b
e
 
o
w
n
e
r
'
s
,
 
w
h
o
s
e
 
t
u
b
e
 
m
o
v
e
m
e
n
t
 
i
n
s
e
r
t
s
 
o
n
e
 
a
t
 
i
t
s
/
/
/
 
f
i
r
s
t
 
s
t
e
p
,
 
s
o
 
o
n
l
y
 
o
b
j
e
c
t
s
 
n
e
v
e
r
 
r
e
v
e
a
l
e
d
,
 
a
n
d
 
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
,
 
r
e
a
d
/
/
/
 
t
h
i
s
 
g
r
o
u
n
d
.
 
I
n
R
a
n
g
e
'
s
 
l
o
w
-
f
l
y
i
n
g
 
s
n
a
p
 
i
s
 
i
t
s
 
c
a
l
l
e
r
'
s
 
r
u
l
e
,
 
n
o
t
 
p
a
r
t
 
o
f
/
/
/
 
t
h
i
s
 
r
e
a
d
.
p
u
b
 
f
n
 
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
 
i
3
2
 
{
 
 
 
 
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
e
x
a
c
t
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
 
o
b
j
e
c
t
_
g
r
o
u
n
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
 
t
e
r
r
a
i
n
)
)
}
/
/
/
 
T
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
o
u
t
 
a
n
 
e
x
a
c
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
t
a
n
d
s
 
o
n
:
 
t
h
e
 
l
i
v
e
/
/
/
 
s
l
o
p
e
d
 
g
r
o
u
n
d
 
a
t
 
i
t
s
 
X
Y
 
p
l
u
s
 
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
 
d
e
c
k
,
 
o
r
 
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
 
(
w
h
i
c
h
 
a
l
r
e
a
d
y
 
i
n
c
l
u
d
e
s
 
a
 
d
e
c
k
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
 
o
b
j
e
c
t
_
g
r
o
u
n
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
 
i
3
2
 
{
 
 
 
 
l
e
t
 
[
x
,
 
y
]
 
=
 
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
_
z
_
a
t
_
x
y
(
[
x
,
 
y
]
,
 
t
e
r
r
a
i
n
)
 
 
 
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
d
e
c
k
;
 
 
 
 
}
 
 
 
 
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
e
l
l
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
.
r
x
(
)
,
 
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
r
y
(
)
)
)
        .and_then(|cell| ground_height_leptons(cell.level, cell.slope_type, x, y).ok())
 
 
 
 
 
 
 
 
.
m
a
p
(
|
g
r
o
u
n
d
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
0
 
 
 
 
 
 
 
 
 
 
 
 
}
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
e
l
s
e
(
|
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
z
(
)
 
a
s
 
i
8
)
 
*
 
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
 
r
e
n
d
e
r
-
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
4
5
9
E
F
0
 
a
n
d
 
G
e
t
Y
S
o
r
t
4
4
9
4
1
0
'
s
 
t
y
p
e
 
a
d
j
u
s
t
m
e
n
t
.
/
/
/
 
O
n
e
4
5
9
E
F
0
 
p
o
r
t
 
f
o
r
 
A
R
T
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
,
 
m
u
z
z
l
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
e
s
,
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
l
 
s
p
a
r
k
l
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
 
Y
S
o
r
t
 
s
t
a
y
s
/
/
/
 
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
;
 
n
e
i
t
h
e
r
 
u
s
e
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
-
c
e
n
t
e
r
 
c
o
o
r
d
s
.
p
u
b
 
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
_
r
e
n
d
e
r
_
o
r
d
e
r
_
p
a
r
t
s
(
 
 
 
 
m
u
t
 
l
o
c
a
t
i
o
n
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
 
 
 
 
t
u
r
r
e
t
_
a
n
i
m
_
i
s
_
v
o
x
e
l
:
 
b
o
o
l
,
 
 
 
 
g
a
t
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
 
(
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
 
i
3
2
)
 
{
 
 
 
 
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
 
=
 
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
s
u
b
(
1
2
8
)
;
 
 
 
 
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
 
=
 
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
s
u
b
(
1
2
8
)
;
 
 
 
 
(
 
 
 
 
 
 
 
 
l
o
c
a
t
i
o
n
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
t
u
r
r
e
t
_
a
n
i
m
_
i
s
_
v
o
x
e
l
)
 
*
 
3
2
 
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
a
t
e
)
 
*
 
1
6
,
 
 
 
 
)
}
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
G
e
t
C
o
o
r
d
s
 
@
 
0
x
0
0
4
4
7
A
C
0
`
'
s
 
X
Y
:
 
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
/
/
/
 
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
 
*
 
1
2
8
`
 
l
e
p
t
o
n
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
 
a
x
i
s
 
o
f
 
i
t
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
.
 
T
h
e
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
 
i
s
 
i
t
s
 
n
o
r
t
h
-
w
e
s
t
 
c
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
,
 
s
o
 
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
s
 
t
h
e
/
/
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
'
s
 
g
e
o
m
e
t
r
i
c
 
c
e
n
t
r
e
.
f
n
 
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
 
2
]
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
)
 
-
>
 
[
i
3
2
;
 
2
]
 
{
 
 
 
 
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
 
 
 
 
[
 
 
 
 
 
 
 
 
l
o
c
a
t
i
o
n
[
0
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
w
i
d
t
h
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
1
2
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
s
u
b
(
1
2
8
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
[
1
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
h
e
i
g
h
t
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
1
2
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
s
u
b
(
1
2
8
)
)
,
 
 
 
 
]
}
/
/
/
 
T
h
e
 
X
Y
 
o
f
 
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
 
G
e
t
C
o
o
r
d
s
 
(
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
4
8
)
.
 
A
 
U
n
i
t
,
 
I
n
f
a
n
t
r
y
 
o
r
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
 
r
e
t
u
r
n
s
 
i
t
s
 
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
G
e
t
C
o
o
r
d
s
 
@
 
0
x
0
0
5
F
6
5
A
0
`
)
.
 
A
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
 
r
e
t
u
r
n
s
 
i
t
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
 
(
[
`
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
c
e
n
t
e
r
_
x
y
`
]
)
,
 
r
e
a
d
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
t
s
 
t
y
p
e
 
s
t
a
m
p
e
d
 
o
n
 
i
t
 
a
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
.
p
u
b
 
f
n
 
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
 
[
i
3
2
;
 
2
]
 
{
 
 
 
 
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
l
o
c
a
t
i
o
n
,
 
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
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
l
o
c
a
t
i
o
n
 
 
 
 
}
}
/
/
/
 
A
n
 
o
b
j
e
c
t
'
s
 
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
+
0
x
9
C
.
.
+
0
x
A
4
`
)
 
a
t
 
i
t
s
 
w
o
r
l
d
 
Z
/
/
/
 
(
[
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
`
]
)
.
p
u
b
 
f
n
 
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
 
 
 
 
l
e
t
 
[
x
,
 
y
]
 
=
 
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
:
 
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
 
t
e
r
r
a
i
n
)
,
 
 
 
 
}
}
/
/
/
 
A
n
 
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
o
o
r
d
s
 
(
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
4
8
)
 
i
n
 
f
u
l
l
:
 
[
`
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
`
]
 
a
t
 
t
h
e
/
/
/
 
o
b
j
e
c
t
'
s
 
w
o
r
l
d
 
Z
 
(
[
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
`
]
)
.
 
A
 
b
u
i
l
d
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
'
s
 
Z
.
 
T
h
a
t
 
Z
 
i
s
 
t
h
e
 
f
l
o
o
r
 
a
t
 
i
t
s
 
L
o
c
a
t
i
o
n
:
 
i
t
s
 
U
n
l
i
m
b
o
 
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
/
/
/
 
p
a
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
C
l
a
s
s
`
 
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
6
C
 
(
`
0
x
0
0
4
6
4
A
7
0
`
)
,
 
w
h
i
c
h
/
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
 
Z
 
w
i
t
h
 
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
'
s
 
g
r
o
u
n
d
 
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
a
t
 
X
Y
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
 
n
o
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
'
s
 
+
0
x
4
C
 
a
p
p
r
o
a
c
h
 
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
 
f
o
r
 
d
o
c
k
s
 
a
n
d
 
b
u
n
k
e
r
s
.
p
u
b
 
f
n
 
o
b
j
e
c
t
_
g
e
t
_
c
o
o
r
d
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
 
 
 
 
l
e
t
 
[
x
,
 
y
]
 
=
 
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
e
n
t
i
t
y
)
;
 
 
 
 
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
:
 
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
 
t
e
r
r
a
i
n
)
,
 
 
 
 
}
}

/// The cell an object physically stands in, as the Cell target the Foot
/// missions anchor their scan on: the raw physical Map565730 Cell receiver,
/// never Foot's HeadTo. Real map cells retain their canonical coordinates;
/// the tagged Cell adapter does not yet preserve a retained Dummy pointer
/// across subsequent stamps.
///
/// Without terrain the object's own cell division answers; with it, the
/// canonical lookup of the object's world XY does. An object's cell is its
/// ground cell whatever its layer, so an aircraft over the map answers the
/// cell below it.
pub(crate) fn physical_cell_target(
    sim: &Simulation,
    id: u64,
) -> Option<crate::sim::combat::TargetKind> {
    let actor = sim.substrate.entities.get(id)?;
    let coord = position_world_coord(&actor.position);
    let cell = sim.resolved_terrain.as_ref().map_or(
        ((coord.x / 256) as i16, (coord.y / 256) as i16),
        |terrain| {
            let query = NativeCellQuery::canonical(terrain);
            terrain.native_cell_coord(query.lookup_world(coord.x, coord.y))
        },
    );
    Some(crate::sim::combat::TargetKind::Cell(
        cell.0 as u16,
        cell.1 as u16,
    ))
}
/
/
/
 
O
b
j
e
c
t
 
v
i
r
t
u
a
l
+
A
4
:
 
O
b
j
e
c
t
4
1
B
D
D
0
 
f
o
r
w
a
r
d
s
 
G
e
t
C
o
o
r
d
s
;
 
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
0
0
A
0
 
a
d
d
s
/
/
/
 
i
t
s
 
t
y
p
e
'
s
 
r
e
t
a
i
n
e
d
 
T
a
r
g
e
t
C
o
o
r
d
O
f
f
s
e
t
 
i
n
 
w
o
r
l
d
 
l
e
p
t
o
n
s
.
 
T
h
i
s
 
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
/
/
/
 
v
i
r
t
u
a
l
+
5
8
,
 
w
h
o
s
e
 
O
b
j
e
c
t
4
1
0
5
4
0
 
f
o
r
w
a
r
d
i
n
g
 
m
u
s
t
 
k
e
e
p
 
t
h
e
 
u
n
s
h
i
f
t
e
d
 
c
e
n
t
r
e
.
/
/
/
 
N
o
 
R
N
G
,
 
t
i
m
e
r
 
o
r
 
s
t
a
t
e
 
m
u
t
a
t
i
o
n
.
 
T
h
e
 
i
n
t
e
g
e
r
 
a
d
d
s
 
m
a
t
c
h
4
5
0
0
C
D
/
4
5
0
0
D
5
/
4
5
0
0
D
9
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
b
j
e
c
t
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
)
 
-
>
 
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
 
 
 
 
l
e
t
 
m
u
t
 
c
o
o
r
d
 
=
 
o
b
j
e
c
t
_
g
e
t
_
c
o
o
r
d
s
(
e
n
t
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
)
;
 
 
 
 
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
k
i
n
d
)
 
=
 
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
 
 
 
 
{
 
 
 
 
 
 
 
 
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
 
k
i
n
d
.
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
_
o
f
f
s
e
t
(
)
;
 
 
 
 
 
 
 
 
c
o
o
r
d
.
x
 
=
 
c
o
o
r
d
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
x
)
;
 
 
 
 
 
 
 
 
c
o
o
r
d
.
y
 
=
 
c
o
o
r
d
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
y
)
;
 
 
 
 
 
 
 
 
c
o
o
r
d
.
z
 
=
 
c
o
o
r
d
.
z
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
z
)
;
 
 
 
 
}
 
 
 
 
c
o
o
r
d
}
/
/
/
 
D
i
s
p
a
t
c
h
 
a
 
r
e
t
a
i
n
e
d
 
T
a
r
g
e
t
'
s
 
v
i
r
t
u
a
l
+
4
8
 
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
 
i
t
s
 
i
d
e
n
t
i
t
y
.
/
/
/
 
O
b
j
e
c
t
5
F
6
5
A
0
/
B
u
i
l
d
i
n
g
4
4
7
A
C
0
 
a
n
d
 
C
e
l
l
4
8
6
8
4
0
 
r
e
m
a
i
n
 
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
e
 
o
w
n
e
r
s
;
/
/
/
 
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
+
4
C
 
a
n
d
 
C
e
l
l
+
5
8
 
(
d
e
c
k
 
t
a
r
g
e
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
)
 
a
r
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
 
q
u
e
r
i
e
s
.
/
/
/
 
R
e
s
c
u
e
4
D
E
0
4
E
/
4
D
E
0
7
3
 
a
n
d
 
A
r
e
a
G
u
a
r
d
4
D
6
F
0
0
 
p
a
s
s
 
t
h
i
s
 
X
Y
Z
 
t
o
 
t
h
e
i
r
 
s
c
a
n
n
e
r
.
p
u
b
 
f
n
 
t
a
r
g
e
t
_
g
e
t
_
c
o
o
r
d
s
(
 
 
 
 
t
a
r
g
e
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
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
,
 
 
 
 
w
o
r
l
d
:
 
&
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
 
O
p
t
i
o
n
<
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
>
 
{
 
 
 
 
m
a
t
c
h
 
t
a
r
g
e
t
 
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
o
m
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
:
:
C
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
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
s
u
p
e
r
:
:
n
a
v
c
o
m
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
c
o
o
r
d
(
r
x
,
 
r
y
,
 
c
e
l
l
s
)
)
 
 
 
 
 
 
 
 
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
c
o
m
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
:
:
E
n
t
i
t
y
(
i
d
)
 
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
e
n
t
i
t
y
)
 
=
 
w
o
r
l
d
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
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
o
b
j
e
c
t
_
g
e
t
_
c
o
o
r
d
s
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
.
m
a
p
(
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
T
e
r
r
a
i
n
7
F
5
2
2
C
+
4
8
 
i
n
h
e
r
i
t
s
 
O
b
j
e
c
t
5
F
6
5
A
0
:
 
i
t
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
'
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
e
t
a
i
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
 
s
u
r
v
i
v
e
s
 
g
r
o
u
n
d
 
c
h
a
n
g
e
s
 
a
n
d
 
e
x
p
i
r
y
.
 
S
o
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
d
o
e
s
 
V
o
x
e
l
A
n
i
m
7
F
6
3
1
8
+
4
8
,
 
a
n
 
A
t
t
a
c
h
e
d
S
y
s
t
e
m
'
s
 
o
w
n
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
(
`
0
x
0
0
7
4
9
8
A
5
`
)
:
 
o
n
l
y
 
i
t
s
 
f
l
i
g
h
t
 
t
a
i
l
 
m
o
v
e
s
 
L
o
c
a
t
i
o
n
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
e
r
r
a
i
n
)
 
=
 
w
o
r
l
d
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
s
.
o
b
j
e
c
t
s
(
)
.
g
e
t
(
&
i
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
o
r
d
 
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
o
r
l
d
_
c
o
o
r
d
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
S
o
m
e
(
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
 
c
o
o
r
d
.
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
y
:
 
c
o
o
r
d
.
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
z
:
 
c
o
o
r
d
.
z
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
o
r
d
 
=
 
w
o
r
l
d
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
s
.
g
e
t
(
i
d
)
?
.
w
o
r
l
d
_
c
o
o
r
d
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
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
 
c
o
o
r
d
.
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
y
:
 
c
o
o
r
d
.
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
z
:
 
c
o
o
r
d
.
z
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
T
a
r
g
e
t
 
v
i
r
t
u
a
l
+
5
8
:
 
O
b
j
e
c
t
4
1
0
5
4
0
 
f
o
r
w
a
r
d
s
 
v
i
r
t
u
a
l
+
4
8
;
 
C
e
l
l
4
8
6
8
9
0
 
u
s
e
s
/
/
/
 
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
 
b
r
i
d
g
e
 
h
e
i
g
h
t
.
 
F
i
r
e
A
t
7
0
B
C
B
0
 
a
n
d
 
p
l
a
n
n
i
n
g
 
F
o
o
t
4
D
8
5
6
0
 
s
h
a
r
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
 
t
a
r
g
e
t
_
g
e
t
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
s
(
 
 
 
 
t
a
r
g
e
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
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
,
 
 
 
 
w
o
r
l
d
:
 
&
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
 
O
p
t
i
o
n
<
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
>
 
{
 
 
 
 
m
a
t
c
h
 
t
a
r
g
e
t
 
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
o
m
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
:
:
C
e
l
l
(
.
.
)
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
a
r
g
e
t
.
c
e
l
l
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
(
t
e
r
r
a
i
n
)
.
m
a
p
(
|
c
o
o
r
d
|
 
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
 
c
o
o
r
d
.
x
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
y
:
 
c
o
o
r
d
.
y
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
z
:
 
c
o
o
r
d
.
z
,
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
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
c
o
m
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
:
:
E
n
t
i
t
y
(
_
)
 
=
>
 
t
a
r
g
e
t
_
g
e
t
_
c
o
o
r
d
s
(
 
 
 
 
 
 
 
 
 
 
 
 
t
a
r
g
e
t
,
 
 
 
 
 
 
 
 
 
 
 
 
w
o
r
l
d
,
 
 
 
 
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
.
m
a
p
(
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
c
a
n
o
n
i
c
a
l
)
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
,
 
 
 
 
}
}
/
/
/
 
F
o
o
t
4
D
8
5
6
0
/
T
e
c
h
n
o
7
0
5
C
A
0
,
 
v
i
r
t
u
a
l
+
4
2
C
.
 
A
n
 
a
t
t
a
c
k
i
n
g
 
o
b
j
e
c
t
 
u
s
e
s
 
T
a
r
C
o
m
;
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
 
F
o
o
t
 
p
r
e
f
e
r
s
 
a
u
x
i
l
i
a
r
y
 
N
a
v
C
o
m
,
 
t
h
e
n
 
N
a
v
C
o
m
.
 
W
i
t
h
o
u
t
 
a
 
r
e
t
a
i
n
e
d
/
/
/
 
t
a
r
g
e
t
 
t
h
e
 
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
9
C
 
L
o
c
a
t
i
o
n
 
i
s
 
r
e
t
u
r
n
e
d
,
 
n
o
t
 
i
t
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
u
r
r
e
n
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
_
c
o
o
r
d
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
 
 
 
 
w
o
r
l
d
:
 
&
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
 
O
p
t
i
o
n
<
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
>
 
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
{
c
o
m
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
,
 
m
i
s
s
i
o
n
:
:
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
}
;
 
 
 
 
l
e
t
 
a
t
t
a
c
k
i
n
g
 
=
 
e
n
t
i
t
y
.
m
i
s
s
i
o
n
.
e
f
f
e
c
t
i
v
e
(
)
.
k
n
o
w
n
(
)
 
=
=
 
S
o
m
e
(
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
:
:
A
t
t
a
c
k
)
;
 
 
 
 
l
e
t
 
t
a
r
g
e
t
 
=
 
i
f
 
a
t
t
a
c
k
i
n
g
 
{
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
a
t
t
a
c
k
_
t
a
r
g
e
t
.
t
a
r
g
e
t
(
)
 
 
 
 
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
 
!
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
 
 
 
 
 
 
 
 
e
n
t
i
t
y
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
v
_
c
o
m
_
a
u
x
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
o
r
(
e
n
t
i
t
y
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
.
n
a
v
_
c
o
m
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
T
a
r
g
e
t
K
i
n
d
:
:
f
r
o
m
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
 
 
 
 
t
a
r
g
e
t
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
 
S
o
m
e
(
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
c
o
o
r
d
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
)
,
 
 
 
 
 
 
 
 
|
t
a
r
g
e
t
|
 
t
a
r
g
e
t
_
g
e
t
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
s
(
t
a
r
g
e
t
,
 
w
o
r
l
d
,
 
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
i
m
p
l
 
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
 
{
 
 
 
 
/
/
/
 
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
D
i
s
t
a
n
c
e
 
@
 
0
x
0
0
5
F
6
3
6
0
`
 
f
r
o
m
 
o
b
j
e
c
t
 
`
i
d
`
 
t
o
 
`
t
a
r
g
e
t
`
:
 
b
o
t
h
 
 
 
 
/
/
/
 
e
n
d
s
'
 
G
e
t
C
o
o
r
d
s
 
(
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
4
8
 
a
t
 
`
0
x
0
0
5
F
6
3
8
3
`
 
a
n
d
 
`
0
x
0
0
5
F
6
3
9
1
`
,
 
 
 
 
/
/
/
 
[
`
t
a
r
g
e
t
_
g
e
t
_
c
o
o
r
d
s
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
o
b
j
e
c
t
_
d
i
s
t
a
n
c
e
`
]
,
 
l
e
s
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
 
T
a
r
g
e
t
'
s
 
 
 
 
/
/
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
.
 
N
o
n
e
 
w
h
e
r
e
 
e
i
t
h
e
r
 
o
b
j
e
c
t
 
i
s
 
g
o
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
 
o
b
j
e
c
t
_
d
i
s
t
a
n
c
e
_
t
o
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
i
d
:
 
u
6
4
,
 
 
 
 
 
 
 
 
t
a
r
g
e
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
b
a
t
:
:
T
a
r
g
e
t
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
i
3
2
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
c
a
n
o
n
i
c
a
l
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
o
o
r
d
s
 
=
 
|
t
a
r
g
e
t
|
 
t
a
r
g
e
t
_
g
e
t
_
c
o
o
r
d
s
(
t
a
r
g
e
t
,
 
s
e
l
f
,
 
c
e
l
l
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
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
m
 
=
 
c
o
o
r
d
s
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
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
:
:
E
n
t
i
t
y
(
i
d
)
)
?
;
 
 
 
 
 
 
 
 
l
e
t
 
t
o
 
=
 
c
o
o
r
d
s
(
t
a
r
g
e
t
)
?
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
 
m
a
t
c
h
 
t
a
r
g
e
t
 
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
o
m
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
:
:
E
n
t
i
t
y
(
t
a
r
g
e
t
)
 
=
>
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
t
a
r
g
e
t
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
n
t
i
t
y
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
b
u
i
l
d
i
n
g
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
w
i
d
t
h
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
h
e
i
g
h
t
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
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
c
o
m
b
a
t
:
:
T
a
r
g
e
t
K
i
n
d
:
:
C
e
l
l
(
.
.
)
 
=
>
 
N
o
n
e
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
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
o
b
j
e
c
t
_
d
i
s
t
a
n
c
e
(
 
 
 
 
 
 
 
 
 
 
 
 
[
f
r
o
m
.
x
,
 
f
r
o
m
.
y
,
 
f
r
o
m
.
z
]
,
 
 
 
 
 
 
 
 
 
 
 
 
[
t
o
.
x
,
 
t
o
.
y
,
 
t
o
.
z
]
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
 
 
 
 
 
 
 
 
)
)
 
 
 
 
}
}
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
:
:
G
e
t
G
r
o
u
n
d
H
e
i
g
h
t
 
@
 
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
 
a
t
 
f
u
l
l
 
w
o
r
l
d
 
X
Y
.
 
W
i
t
h
 
r
e
s
o
l
v
e
d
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
 
t
h
a
t
 
i
s
 
[
`
q
u
e
r
y
_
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
`
]
 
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
a
n
o
n
i
c
a
l
 
q
u
e
r
y
.
 
A
/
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
 
c
e
l
l
'
s
 
l
e
v
e
l
 
a
n
d
 
s
l
o
p
e
 
o
n
l
y
 
f
o
r
 
h
e
a
d
l
e
s
s
 
c
a
l
l
e
r
s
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
e
i
t
h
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
 
c
e
l
l
.
f
n
 
g
r
o
u
n
d
_
a
t
(
 
 
 
 
w
o
r
l
d
_
x
y
:
 
[
i
3
2
;
 
2
]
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
 
 
 
 
p
a
t
h
_
g
r
i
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
P
a
t
h
G
r
i
d
>
,
) -> Option<Result<i32, String>> {
 
 
 
 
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
 
t
e
r
r
a
i
n
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
o
i
n
t
 
=
 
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
 
w
o
r
l
d
_
x
y
[
0
]
,
 
 
 
 
 
 
 
 
 
 
 
 
y
:
 
w
o
r
l
d
_
x
y
[
1
]
,
 
 
 
 
 
 
 
 
 
 
 
 
z
:
 
0
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
S
o
m
e
(
q
u
e
r
y
_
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
(
 
 
 
 
 
 
 
 
 
 
 
 
&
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
c
a
n
o
n
i
c
a
l
(
t
e
r
r
a
i
n
)
,
 
 
 
 
 
 
 
 
 
 
 
 
p
o
i
n
t
,
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
r
x
 
=
 
(
w
o
r
l
d
_
x
y
[
0
]
 
/
 
2
5
6
)
 
a
s
 
i
1
6
;
 
 
 
 
l
e
t
 
r
y
 
=
 
(
w
o
r
l
d
_
x
y
[
1
]
 
/
 
2
5
6
)
 
a
s
 
i
1
6
;
 
 
 
 
l
e
t
 
c
e
l
l
 
=
 
p
a
t
h
_
g
r
i
d
?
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
?
;
    Some(
        ground_height_leptons(cell.ground_level, cell.slope_type, world_xy[0], world_xy[1])
            .map_err(|error| format!("{error:?}")),
    )
}

/// The sampled ground, or `None` (keeping the raw Z) for a slope the evaluator
/// does not model.
fn supported_ground(ground: Result<i32, String>, world_xy: [i32; 2]) -> Option<i32> {
    ground
        .inspect_err(|error| log::warn!("ground pose at {world_xy:?}: {error}; retaining raw Z"))
        .ok()
}
/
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
 
l
i
v
e
 
s
u
r
f
a
c
e
 
a
t
 
f
u
l
l
 
w
o
r
l
d
 
X
Y
:
 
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
u
s
 
t
h
e
 
d
e
c
k
 
w
h
e
n
/
/
/
 
`
o
n
_
b
r
i
d
g
e
`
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
 
Z
 
S
e
t
H
e
i
g
h
t
(
0
)
 
w
r
i
t
e
s
.
 
M
i
s
s
i
n
g
 
h
e
a
d
l
e
s
s
 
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
a
l
l
e
r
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
 
g
r
o
u
n
d
_
s
u
r
f
a
c
e
_
z
_
a
t
(
 
 
 
 
w
o
r
l
d
_
x
y
:
 
[
i
3
2
;
 
2
]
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
 
 
 
 
p
a
t
h
_
g
r
i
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
P
a
t
h
G
r
i
d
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
i
3
2
>
 
{
 
 
 
 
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
_
z
_
a
t
_
x
y
(
w
o
r
l
d
_
x
y
,
 
t
e
r
r
a
i
n
)
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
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
;
 
 
 
 
}
    let ground = supported_ground(ground_at(world_xy, terrain, path_grid)?, world_xy)?;
 
 
 
 
S
o
m
e
(
z
_
a
t
_
h
e
i
g
h
t
(
g
r
o
u
n
d
,
 
0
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
)
}
f
n
 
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
_
z
_
a
t
_
x
y
(
 
 
 
 
w
o
r
l
d
_
x
y
:
 
[
i
3
2
;
 
2
]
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
 
O
p
t
i
o
n
<
i
3
2
>
 
{
 
 
 
 
l
e
t
 
[
x
,
 
y
]
 
=
 
w
o
r
l
d
_
x
y
;
 
 
 
 
l
e
t
 
p
a
c
k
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
 
t
e
r
r
a
i
n
?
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
p
a
c
k
e
d
(
x
)
,
 
p
a
c
k
e
d
(
y
)
)
?
;
 
 
 
 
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
_
z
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
 
l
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
 
Z
 
f
o
r
 
a
 
c
a
l
l
e
r
 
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
 
C
e
l
l
.
p
u
b
 
f
n
 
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
_
z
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
 
c
e
l
l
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
 
-
>
 
O
p
t
i
o
n
<
i
3
2
>
 
{
 
 
 
 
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
a
t
(
c
e
l
l
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
l
e
v
e
l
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
l
e
v
e
l
)
 
*
 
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
/
/
/
 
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
 
@
 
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
`
'
s
 
Z
 
f
o
r
 
a
 
s
a
m
p
l
e
d
 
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
/
/
/
 
r
e
q
u
e
s
t
e
d
 
h
e
i
g
h
t
 
g
a
i
n
s
 
t
h
e
 
d
e
c
k
 
(
`
[
0
x
0
0
A
C
1
3
B
C
]
`
)
 
w
h
e
n
 
O
n
B
r
i
d
g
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
5
F
5
F
A
B
.
.
0
x
0
0
5
F
5
F
B
5
`
)
,
 
t
h
e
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
 
u
n
d
e
r
 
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
7
8
0
8
0
`
)
 
i
s
 
a
d
d
e
d
 
(
`
0
x
0
0
5
F
5
F
F
B
`
,
 
`
0
x
0
0
5
F
6
0
4
4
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
 
z
_
a
t
_
h
e
i
g
h
t
(
g
r
o
u
n
d
:
 
i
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
3
2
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
 
i
3
2
 
{
 
 
 
 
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
h
e
i
g
h
t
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
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
0
 
 
 
 
}
)
}
/
/
/
 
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
G
e
t
H
e
i
g
h
t
 
@
 
0
x
0
0
5
F
5
F
4
0
`
 
f
o
r
 
a
 
s
a
m
p
l
e
d
 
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
 
Z
 
l
e
s
s
 
t
h
e
/
/
/
 
g
r
o
u
n
d
 
a
n
d
,
 
O
n
B
r
i
d
g
e
,
 
t
h
e
 
d
e
c
k
.
 
T
h
e
 
i
n
v
e
r
s
e
 
o
f
 
[
`
z
_
a
t
_
h
e
i
g
h
t
`
]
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
_
a
t
_
z
(
z
:
 
i
3
2
,
 
g
r
o
u
n
d
:
 
i
3
2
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
 
i
3
2
 
{
 
 
 
 
z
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
g
r
o
u
n
d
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
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
0
 
 
 
 
}
)
}
i
m
p
l
 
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
 
{
 
 
 
 
/
/
/
 
`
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
S
e
t
L
o
c
a
t
i
o
n
`
 
i
n
 
f
u
l
l
:
 
a
 
m
a
r
k
e
d
 
o
b
j
e
c
t
 
(
`
+
0
x
7
4
`
)
 
l
e
a
v
e
s
 
i
t
s
 
 
 
 
/
/
/
 
c
e
l
l
 
t
h
r
o
u
g
h
 
M
a
r
k
(
U
P
)
 
a
n
d
 
r
e
j
o
i
n
s
 
i
t
 
t
h
r
o
u
g
h
 
M
a
r
k
(
D
O
W
N
)
 
a
r
o
u
n
d
 
t
h
e
 
 
 
 
/
/
/
 
w
r
i
t
e
 
(
`
0
x
0
0
4
D
B
8
3
F
.
.
0
x
0
0
4
D
B
8
6
6
`
)
;
 
e
i
t
h
e
r
 
w
a
y
 
[
`
f
o
o
t
_
s
e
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
]
 
 
 
 
/
/
/
 
d
o
e
s
 
t
h
e
 
w
r
i
t
e
 
a
n
d
 
t
h
e
 
O
p
e
n
T
o
p
p
e
d
 
r
i
d
e
r
s
.
 
 
 
 
p
u
b
 
f
n
 
f
o
o
t
_
s
e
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
_
m
a
r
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
 
 
 
 
 
 
 
 
i
d
:
 
u
6
4
,
 
 
 
 
 
 
 
 
c
o
o
r
d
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
 
 
 
 
 
 
 
 
r
e
g
i
s
t
r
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
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
a
r
k
e
d
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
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
_
a
n
d
(
|
e
n
t
i
t
y
|
 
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
c
e
l
l
_
m
a
r
k
e
d
(
)
)
;
 
 
 
 
 
 
 
 
i
f
 
m
a
r
k
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
o
t
_
m
a
r
k
_
r
e
m
o
v
e
(
i
d
,
 
r
u
l
e
s
,
 
r
e
g
i
s
t
r
y
,
 
e
f
f
e
c
t
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
o
t
_
s
e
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
m
u
t
 
s
e
l
f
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
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
c
o
o
r
d
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
e
l
f
.
i
n
t
e
r
n
e
r
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
i
f
 
m
a
r
k
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
o
t
_
m
a
r
k
_
p
u
t
(
i
d
,
 
r
u
l
e
s
,
 
r
e
g
i
s
t
r
y
,
 
e
f
f
e
c
t
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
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
 
@
 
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
`
 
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
 
i
d
.
 
A
 
m
a
r
k
e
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
 
(
`
+
0
x
7
4
`
)
 
l
e
a
v
e
s
 
i
t
s
 
c
e
l
l
 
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
 
o
w
n
 
M
a
r
k
 
(
v
t
+
0
x
1
2
4
,
 
`
0
x
0
0
5
F
5
F
C
8
`
)
 
 
 
 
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
 
Z
 
w
r
i
t
e
 
a
n
d
 
m
a
r
k
s
 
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
 
i
t
 
(
`
0
x
0
0
5
F
6
0
0
9
`
)
,
 
s
o
 
a
 
F
o
o
t
 
 
 
 
/
/
/
 
i
s
 
p
r
e
p
e
n
d
e
d
 
t
o
 
i
t
s
 
c
e
l
l
'
s
 
l
i
s
t
 
a
g
a
i
n
 
a
n
d
 
t
h
e
 
c
e
l
l
 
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
s
.
 
T
h
a
t
 
 
 
 
/
/
/
 
h
a
p
p
e
n
s
 
a
t
 
a
 
c
r
a
s
h
 
i
m
p
a
c
t
 
(
F
l
y
 
`
0
x
0
0
4
C
D
7
B
F
`
,
 
J
u
m
p
j
e
t
 
n
o
t
i
c
e
 
 
 
 
/
/
/
 
`
0
x
0
0
7
4
6
1
B
9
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
 
n
o
t
i
c
e
 
`
0
x
0
0
5
2
2
B
7
D
`
/
`
0
x
0
0
5
2
2
B
8
B
`
)
 
a
n
d
 
a
 
f
a
l
l
'
s
 
 
 
 
/
/
/
 
l
a
n
d
i
n
g
 
(
`
0
x
0
0
5
F
3
F
7
A
`
)
.
 
A
n
 
u
n
m
a
r
k
e
d
 
o
b
j
e
c
t
 
t
a
k
e
s
 
t
h
e
 
Z
 
w
r
i
t
e
 
a
l
o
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
h
e
i
g
h
t
_
u
n
m
a
r
k
e
d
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
h
e
i
g
h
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
 
 
 
 
 
 
 
 
i
d
:
 
u
6
4
,
 
 
 
 
 
 
 
 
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
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
o
n
t
e
x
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
w
o
r
l
d
:
:
U
n
i
n
i
t
C
o
n
t
e
x
t
:
:
n
e
w
(
r
u
l
e
s
)
.
w
i
t
h
_
e
f
f
e
c
t
s
(
e
f
f
e
c
t
s
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
a
r
k
e
d
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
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
_
a
n
d
(
|
e
n
t
i
t
y
|
 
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
c
e
l
l
_
m
a
r
k
e
d
(
)
)
;
 
 
 
 
 
 
 
 
i
f
 
m
a
r
k
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
u
n
m
a
r
k
_
e
n
t
i
t
y
_
r
e
m
o
v
e
(
i
d
,
 
c
o
n
t
e
x
t
.
r
e
b
o
r
r
o
w
(
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
S
e
l
f
:
:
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
h
e
i
g
h
t
_
u
n
m
a
r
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
,
 
&
s
e
l
f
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
 
i
d
,
 
h
e
i
g
h
t
)
;
 
 
 
 
 
 
 
 
i
f
 
m
a
r
k
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
m
a
r
k
_
e
n
t
i
t
y
_
p
u
t
(
i
d
,
 
c
o
n
t
e
x
t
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
H
e
i
g
h
t
'
s
 
u
n
m
a
r
k
e
d
 
a
r
m
 
(
`
0
x
0
0
5
F
6
0
1
7
.
.
`
)
:
 
[
`
s
e
t
_
h
e
i
g
h
t
`
]
 
f
o
r
 
a
n
 
 
 
 
/
/
/
 
o
b
j
e
c
t
 
i
d
.
 
H
o
v
e
r
'
s
 
a
l
t
i
t
u
d
e
 
s
t
e
p
 
(
`
0
x
0
0
5
1
3
E
7
4
.
.
0
x
0
0
5
1
3
E
8
C
`
)
 
c
l
e
a
r
s
 
 
 
 
/
/
/
 
`
+
0
x
7
4
`
 
a
r
o
u
n
d
 
i
t
s
 
S
e
t
H
e
i
g
h
t
,
 
s
o
 
i
t
 
a
l
w
a
y
s
 
t
a
k
e
s
 
t
h
i
s
 
a
r
m
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
I
t
 
s
a
m
p
l
e
s
 
t
e
r
r
a
i
n
 
o
n
l
y
,
 
a
s
 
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
[
`
c
u
r
r
e
n
t
_
f
l
y
_
h
e
i
g
h
t
`
]
)
 
d
o
e
s
,
 
s
o
 
 
 
 
/
/
/
 
`
S
e
t
H
e
i
g
h
t
(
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
)
 
+
 
n
)
`
 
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
s
 
w
i
t
h
o
u
t
 
a
 
m
a
p
 
t
o
o
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
[
`
c
u
r
r
e
n
t
_
f
l
y
_
h
e
i
g
h
t
`
]
:
 
s
u
p
e
r
:
:
a
i
r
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
c
u
r
r
e
n
t
_
f
l
y
_
h
e
i
g
h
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
h
e
i
g
h
t
_
u
n
m
a
r
k
e
d
(
 
 
 
 
 
 
 
 
s
u
b
s
t
r
a
t
e
:
 
&
m
u
t
 
O
b
j
e
c
t
S
u
b
s
t
r
a
t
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
 
&
O
p
t
i
o
n
<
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
 
 
 
 
 
 
 
 
i
d
:
 
u
6
4
,
 
 
 
 
 
 
 
 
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
e
n
t
i
t
y
)
 
=
 
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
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
n
_
b
r
i
d
g
e
 
=
 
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
h
e
i
g
h
t
(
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
 
h
e
i
g
h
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
 
N
o
n
e
)
;
 
 
 
 
}
}
/
/
/
 
O
b
j
e
c
t
+
1
C
4
 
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
G
e
t
C
e
l
l
 
@
 
0
x
0
0
5
F
6
A
1
0
`
)
 
f
o
r
 
a
 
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
 
i
n
 
t
h
e
/
/
/
 
c
a
l
l
e
r
'
s
 
o
w
n
 
C
e
l
l
 
q
u
e
r
y
:
 
v
i
r
t
u
a
l
+
4
C
 
w
i
t
h
 
a
 
n
u
l
l
 
r
e
q
u
e
s
t
e
r
/
/
/
 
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
n
a
v
c
o
m
:
:
o
b
j
e
c
t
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
]
)
,
 
t
h
e
n
 
o
n
e
 
l
o
o
k
u
p
.
p
u
b
 
f
n
 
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
 
 
 
 
c
e
l
l
s
:
 
&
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
,
 
 
 
 
)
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
 
=
 
s
u
p
e
r
:
:
n
a
v
c
o
m
:
:
o
b
j
e
c
t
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
,
 
 
 
 
 
 
 
 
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
.
t
e
r
r
a
i
n
(
)
)
,
 
 
 
 
 
 
 
 
r
u
l
e
s
,
 
 
 
 
 
 
 
 
|
|
 
E
r
r
(
"
a
 
n
u
l
l
 
r
e
q
u
e
s
t
e
r
 
h
a
s
 
n
o
 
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
"
.
i
n
t
o
(
)
)
,
 
 
 
 
)
?
;
 
 
 
 
O
k
(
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
l
o
o
k
u
p
(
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
,
 
c
e
l
l
s
)
)
}
/
/
/
 
G
e
t
C
e
l
l
'
s
 
t
a
i
l
 
(
`
0
x
0
0
5
F
6
A
1
F
.
.
0
x
0
0
5
F
6
A
5
A
`
)
:
 
t
h
e
 
X
Y
 
t
r
u
n
c
a
t
e
d
 
t
o
w
a
r
d
 
z
e
r
o
 
t
o
/
/
/
 
s
i
g
n
e
d
 
c
e
l
l
 
w
o
r
d
s
,
 
t
h
e
n
 
o
n
e
 
M
a
p
5
6
5
7
A
0
 
l
o
o
k
u
p
.
f
n
 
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
l
o
o
k
u
p
(
 
 
 
 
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
 
 
 
 
c
e
l
l
s
:
 
&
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
 
{
 
 
 
 
c
e
l
l
s
.
l
o
o
k
u
p
(
(
(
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
x
 
/
 
2
5
6
)
 
a
s
 
i
1
6
,
 
(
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
y
 
/
 
2
5
6
)
 
a
s
 
i
1
6
)
)
}