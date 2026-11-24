/
/
!
 
T
e
s
t
s
 
f
o
r
 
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
 
a
n
d
 
P
a
t
h
G
r
i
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
.
/
/
!
/
/
!
 
E
x
t
r
a
c
t
e
d
 
f
r
o
m
 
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
 
t
h
e
 
4
0
0
-
l
i
n
e
 
l
i
m
i
t
.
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
{
T
u
b
e
F
a
c
t
,
 
T
u
b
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
use crate::sim::pathfinding::GoalField;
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
,
 
Z
o
n
e
R
e
c
o
r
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
f
n
 
b
r
i
d
g
e
_
t
e
s
t
_
c
e
l
l
(
l
e
v
e
l
:
 
u
8
,
 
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
)
 
-
>
 
P
a
t
h
C
e
l
l
 
{
 
 
 
 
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
:
 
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
}
/
/
/
 
A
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
 
i
s
 
h
e
l
d
 
o
u
t
 
o
f
 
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
;
 
o
n
 
a
 
t
i
e
 
t
h
e
/
/
/
 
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
1
E
2
`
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
 
t
h
e
_
h
e
l
d
_
c
h
i
l
d
_
g
i
v
e
s
_
w
a
y
_
t
o
_
a
n
_
e
q
u
a
l
_
o
p
e
n
_
r
o
o
t
(
)
 
{
 
 
 
 
l
e
t
 
n
o
d
e
 
=
 
|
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
 
x
:
 
u
1
6
|
 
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
:
 
0
.
0
,
 
 
 
 
 
 
 
 
x
,
 
 
 
 
 
 
 
 
y
:
 
0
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
 
m
u
t
 
o
p
e
n
 
=
 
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
;
 
 
 
 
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
 
 
 
 
f
o
r
 
(
x
,
 
f
_
c
o
s
t
)
 
i
n
 
[
(
1
,
 
5
.
0
)
,
 
(
2
,
 
3
.
0
)
,
 
(
3
,
 
3
.
0
)
]
 
{
 
 
 
 
 
 
 
 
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
 
&
m
u
t
 
o
p
e
n
,
 
n
o
d
e
(
f
_
c
o
s
t
,
 
x
)
)
;
 
 
 
 
}
 
 
 
 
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
 
3
.
0
 
r
e
p
l
a
c
e
d
 
5
.
0
 
a
s
 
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
;
 
t
h
e
 
s
e
c
o
n
d
 
w
e
n
t
 
t
o
 
t
h
e
 
 
 
 
/
/
 
o
p
e
n
 
l
i
s
t
.
 
 
 
 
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
h
e
l
d
.
m
a
p
(
|
n
|
 
n
.
x
)
,
 
S
o
m
e
(
2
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
 
&
m
u
t
 
o
p
e
n
)
.
m
a
p
(
|
n
|
 
n
.
x
)
,
 
S
o
m
e
(
3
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
.
m
a
p
(
|
n
|
 
n
.
x
)
,
 
S
o
m
e
(
2
)
)
;
 
 
 
 
/
/
 
A
 
h
e
l
d
 
c
h
i
l
d
 
c
h
e
a
p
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
o
o
t
 
g
o
e
s
 
n
e
x
t
.
 
 
 
 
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
S
o
m
e
(
n
o
d
e
(
1
.
0
,
 
4
)
)
,
 
&
m
u
t
 
o
p
e
n
)
.
m
a
p
(
|
n
|
 
n
.
x
)
,
 
 
 
 
 
 
 
 
S
o
m
e
(
4
)
 
 
 
 
)
;
}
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
 
1
0
,
0
0
0
 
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
.
/
/
/
 
I
n
 
a
 
c
o
r
r
i
d
o
r
 
e
a
c
h
 
e
x
p
a
n
s
i
o
n
 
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
 
n
e
w
 
c
e
l
l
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
 
1
0
,
0
0
0
/
/
/
 
c
e
l
l
s
 
a
w
a
y
 
i
s
 
f
o
u
n
d
 
a
t
 
t
h
a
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
 
a
_
r
o
u
t
e
_
f
o
u
n
d
_
a
f
t
e
r
_
e
x
a
c
t
l
y
_
t
e
n
_
t
h
o
u
s
a
n
d
_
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
_
i
s
_
r
e
f
u
s
e
d
(
)
 
{
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
n
e
w
(
1
0
_
0
0
2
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
!
(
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
&
g
r
i
d
,
 
(
0
,
 
0
)
,
 
(
9
_
9
9
9
,
 
0
)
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
n
d
_
p
a
t
h
(
&
g
r
i
d
,
 
(
0
,
 
0
)
,
 
(
1
0
_
0
0
0
,
 
0
)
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
n
d
_
p
a
t
h
(
&
g
r
i
d
,
 
(
0
,
 
0
)
,
 
(
1
0
_
0
0
1
,
 
0
)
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
s
 
t
h
e
 
g
o
a
l
 
o
n
l
y
 
f
r
o
m
 
o
n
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
,
 
a
t
 
c
l
a
s
s
 
5
 
(
b
a
s
e
 
2
0
)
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
/
/
/
 
i
t
 
f
r
o
m
 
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
.
s
t
r
u
c
t
 
O
n
e
D
o
o
r
G
o
a
l
 
{
 
 
 
 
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
 
 
 
 
d
o
o
r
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
 
O
n
e
D
o
o
r
G
o
a
l
 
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
a
n
d
i
d
a
t
e
)
 
=
 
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
A
*
 
a
s
k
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
"
)
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
O
k
(
i
f
 
c
a
n
d
i
d
a
t
e
 
!
=
 
s
e
l
f
.
g
o
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
0
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
i
f
 
q
u
e
r
y
.
f
r
o
m
 
=
=
 
S
o
m
e
(
s
e
l
f
.
d
o
o
r
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
5
 
 
 
 
 
 
 
 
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
b
o
u
t
 
a
g
a
i
n
 
f
r
o
m
 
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
 
w
h
o
s
e
 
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
/
/
/
 
1
.
0
0
9
 
b
e
l
o
w
 
t
h
e
 
g
o
a
l
 
n
o
d
e
'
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
 
R
e
f
u
s
e
d
 
t
h
e
r
e
,
 
t
h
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
n
d
s
 
a
t
 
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
u
r
 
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
7
D
`
)
 
a
n
d
 
n
e
v
e
r
 
e
x
p
a
n
d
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
/
/
/
 
n
o
d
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
c
l
o
s
e
d
_
g
o
a
l
_
r
e
f
u
s
e
d
_
f
r
o
m
_
a
_
c
h
e
a
p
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
e
n
d
s
_
t
h
e
_
r
o
u
t
e
_
t
h
e
r
e
(
)
 
{
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
n
e
w
(
3
,
 
2
)
;
 
 
 
 
l
e
t
 
e
n
t
r
y
 
=
 
O
n
e
D
o
o
r
G
o
a
l
 
{
 
 
 
 
 
 
 
 
g
o
a
l
:
 
(
2
,
 
0
)
,
 
 
 
 
 
 
 
 
d
o
o
r
:
 
(
1
,
 
0
)
,
 
 
 
 
}
;
 
 
 
 
l
e
t
 
p
a
t
h
 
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
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
(
0
,
 
0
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
,
 
 
 
 
 
 
 
 
(
2
,
 
0
)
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
e
n
t
r
y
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
 
 
 
 
/
/
 
T
h
e
 
g
o
a
l
'
s
 
n
o
d
e
 
c
a
m
e
 
f
r
o
m
 
t
h
e
 
d
o
o
r
 
a
t
 
g
 
a
b
o
u
t
 
2
1
;
 
t
h
e
 
d
i
a
g
o
n
a
l
 
(
1
,
 
1
)
 
 
 
 
/
/
 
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
t
 
g
 
a
b
o
u
t
 
1
 
a
n
d
 
f
i
n
d
s
 
i
t
 
r
e
f
u
s
e
d
.
 
 
 
 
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
 
 
 
 
 
 
 
 
p
a
t
h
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
s
t
e
p
|
 
(
s
t
e
p
.
r
x
,
 
s
t
e
p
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
,
 
 
 
 
 
 
 
 
[
(
0
,
 
0
)
,
 
(
1
,
 
1
)
]
 
 
 
 
)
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
 
b
u
t
 
`
w
a
l
l
s
`
 
(
c
l
a
s
s
 
7
)
,
 
r
e
c
o
r
d
i
n
g
 
e
a
c
h
 
a
s
k
 
a
s
 
i
t
s
/
/
/
 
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
 
a
n
d
 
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
s
t
r
u
c
t
 
A
s
k
L
o
g
 
{
 
 
 
 
w
a
l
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
,
 
 
 
 
a
s
k
s
:
 
R
e
f
C
e
l
l
<
V
e
c
<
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
,
 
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
 
i
3
2
)
>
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
 
A
s
k
L
o
g
 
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
a
n
d
i
d
a
t
e
)
 
=
 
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
A
*
 
a
s
k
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
"
)
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
m
 
=
 
q
u
e
r
y
.
f
r
o
m
.
e
x
p
e
c
t
(
"
A
*
 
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
"
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
a
s
k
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
p
u
s
h
(
(
f
r
o
m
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
,
 
q
u
e
r
y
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
)
)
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
w
a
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
&
c
a
n
d
i
d
a
t
e
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
7
 
 
 
 
 
 
 
 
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
}
/
/
/
 
A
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
 
a
s
k
s
 
a
b
o
u
t
 
e
a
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
d
 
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
 
t
h
e
 
g
r
i
d
 
t
h
a
t
 
h
a
s
 
n
o
/
/
/
 
n
o
d
e
 
y
e
t
,
 
i
n
 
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
,
 
a
n
d
 
a
b
o
u
t
 
n
o
 
o
t
h
e
r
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
F
5
4
`
)
.
 
A
n
 
a
d
m
i
t
t
e
d
 
c
e
l
l
 
g
e
t
s
 
i
t
s
 
n
o
d
e
 
a
t
 
o
n
c
e
,
 
s
o
 
i
t
/
/
/
 
i
s
 
n
e
v
e
r
 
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
,
 
w
h
i
l
e
 
a
 
r
e
f
u
s
e
d
 
w
a
l
l
 
i
s
 
a
s
k
e
d
 
f
r
o
m
 
e
a
c
h
 
s
i
d
e
.
 
T
h
e
/
/
/
 
h
o
l
e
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
s
 
a
r
e
 
n
o
t
 
i
n
t
e
r
i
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
 
i
s
 
t
e
s
t
e
d
.
 
T
h
e
/
/
/
 
g
o
a
l
 
i
s
 
l
e
f
t
 
o
u
t
:
 
a
 
c
l
o
s
e
d
 
g
o
a
l
 
m
a
y
 
b
e
 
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
`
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
 
a
n
_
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
a
s
k
s
_
i
t
s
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
_
w
i
t
h
o
u
t
_
a
_
n
o
d
e
_
i
n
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
8
,
 
8
,
 
m
a
k
e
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
)
;
 
 
 
 
l
e
t
 
h
o
l
e
 
=
 
(
2
,
 
2
)
;
 
 
 
 
l
e
t
 
a
l
l
o
c
a
t
e
d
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
8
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
y
|
 
(
0
.
.
8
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
x
|
 
(
x
,
 
y
)
)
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
&
c
e
l
l
|
 
c
e
l
l
 
!
=
 
h
o
l
e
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
 
 
 
 
t
e
r
r
a
i
n
.
t
e
s
t
_
s
e
t
_
n
a
t
i
v
e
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
_
c
e
l
l
s
(
&
a
l
l
o
c
a
t
e
d
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
e
n
t
r
y
 
=
 
A
s
k
L
o
g
 
{
 
 
 
 
 
 
 
 
w
a
l
l
s
:
 
(
1
.
.
8
)
.
m
a
p
(
|
y
|
 
(
4
,
 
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
,
 
 
 
 
 
 
 
 
a
s
k
s
:
 
R
e
f
C
e
l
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
,
 
 
 
 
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
 
g
o
a
l
)
 
=
 
(
(
1
,
 
4
)
,
 
(
6
,
 
4
)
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
(
 
 
 
 
 
 
 
 
&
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
:
 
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
&
e
n
t
r
y
)
 
 
 
 
 
 
 
 
}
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
a
 
r
o
u
t
e
 
r
o
u
n
d
 
t
h
e
 
w
a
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
 
a
d
m
i
t
t
e
d
 
=
 
v
e
c
!
[
s
t
a
r
t
]
;
 
 
 
 
f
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
 
i
n
 
e
n
t
r
y
.
a
s
k
s
.
b
o
r
r
o
w
(
)
.
c
h
u
n
k
_
b
y
(
|
a
,
 
b
|
 
a
.
0
 
=
=
 
b
.
0
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
f
r
o
m
 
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
[
0
]
.
0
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
:
 
V
e
c
<
i
3
2
>
 
=
 
(
0
.
.
8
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
&
d
i
r
e
c
t
i
o
n
|
 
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
 
a
s
 
u
s
i
z
e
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
f
r
o
m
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
f
r
o
m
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
 
c
e
l
l
 
=
 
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
0
.
.
8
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
x
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
(
0
.
.
8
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
y
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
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
c
e
l
l
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
c
e
l
l
 
!
=
 
g
o
a
l
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
a
d
m
i
t
t
e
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
&
c
e
l
l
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
 
a
s
k
e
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
a
s
k
|
 
a
s
k
.
1
 
!
=
 
g
o
a
l
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
a
s
k
|
 
a
s
k
.
2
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
a
s
k
e
d
,
 
e
x
p
e
c
t
e
d
,
 
"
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
 
o
f
 
{
f
r
o
m
:
?
}
"
)
;
 
 
 
 
 
 
 
 
a
d
m
i
t
t
e
d
.
e
x
t
e
n
d
(
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
a
n
s
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
a
s
k
|
 
a
s
k
.
1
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
 
!
e
n
t
r
y
.
w
a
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
c
e
l
l
)
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
b
e
s
i
d
e
_
h
o
l
e
 
=
 
 
 
 
 
 
 
 
|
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
|
 
c
e
l
l
.
0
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
o
l
e
.
0
)
 
<
=
 
1
 
&
&
 
c
e
l
l
.
1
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
o
l
e
.
1
)
 
<
=
 
1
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
t
r
y
.
a
s
k
s
.
b
o
r
r
o
w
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
a
n
y
(
|
a
s
k
|
 
b
e
s
i
d
e
_
h
o
l
e
(
a
s
k
.
0
)
)
,
 
 
 
 
 
 
 
 
"
t
h
e
 
f
l
o
o
d
 
e
x
p
a
n
d
s
 
c
e
l
l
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
 
h
o
l
e
"
 
 
 
 
)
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
 
a
n
d
 
s
t
o
p
s
 
t
h
e
 
s
e
a
r
c
h
 
a
t
 
i
t
s
 
`
s
t
o
p
_
a
t
`
t
h
 
a
s
k
 
w
h
e
t
h
e
r
 
i
t
/
/
/
 
g
o
e
s
 
o
n
,
 
r
e
c
o
r
d
i
n
g
 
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
 
e
a
c
h
 
a
s
k
 
r
e
p
o
r
t
s
.
s
t
r
u
c
t
 
S
t
o
p
p
e
r
 
{
 
 
 
 
s
t
o
p
_
a
t
:
 
u
s
i
z
e
,
 
 
 
 
a
s
k
e
d
:
 
R
e
f
C
e
l
l
<
V
e
c
<
u
3
2
>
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
 
S
t
o
p
p
e
r
 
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
 
_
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
 
 
 
 
 
 
 
 
O
k
(
0
)
 
 
 
 
}
 
 
 
 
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
 
s
e
l
f
.
a
s
k
e
d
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
;
 
 
 
 
 
 
 
 
a
s
k
e
d
.
p
u
s
h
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
;
 
 
 
 
 
 
 
 
a
s
k
e
d
.
l
e
n
(
)
 
<
 
s
e
l
f
.
s
t
o
p
_
a
t
 
 
 
 
}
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
 
i
s
 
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
 
1
,
0
2
4
 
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
h
e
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
.
 
A
 
s
t
o
p
 
f
a
i
l
s
 
i
t
 
t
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
o
s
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
;
/
/
/
 
g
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
r
e
c
e
i
v
e
r
_
s
t
o
p
s
_
t
h
e
_
s
e
a
r
c
h
_
a
f
t
e
r
_
a
_
s
t
r
i
d
e
_
o
f
_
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
(
)
 
{
 
 
 
 
/
/
 
I
n
 
a
 
c
o
r
r
i
d
o
r
 
e
a
c
h
 
e
x
p
a
n
s
i
o
n
 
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
 
n
e
w
 
c
e
l
l
.
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
n
e
w
(
3
_
0
0
0
,
 
1
)
;
 
 
 
 
l
e
t
 
s
e
a
r
c
h
 
=
 
|
s
t
o
p
_
a
t
|
 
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
 
S
t
o
p
p
e
r
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
o
p
_
a
t
,
 
 
 
 
 
 
 
 
 
 
 
 
a
s
k
e
d
:
 
R
e
f
C
e
l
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
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
b
e
f
o
r
e
 
=
 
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
;
 
 
 
 
 
 
 
 
l
e
t
 
f
o
u
n
d
 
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
 
 
 
 
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
(
0
,
 
0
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
,
 
 
 
 
 
 
 
 
 
 
 
 
(
2
_
9
9
9
,
 
0
)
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
e
n
t
r
y
)
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
f
o
u
n
d
.
m
a
p
(
|
p
a
t
h
|
 
p
a
t
h
.
l
e
n
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
b
e
f
o
r
e
,
 
 
 
 
 
 
 
 
 
 
 
 
e
n
t
r
y
.
a
s
k
e
d
.
i
n
t
o
_
i
n
n
e
r
(
)
,
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
s
e
a
r
c
h
(
2
)
,
 
 
 
 
 
 
 
 
(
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
,
 
2
_
0
4
8
,
 
v
e
c
!
[
1
_
0
2
4
,
 
2
_
0
4
8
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
_
e
q
!
(
s
e
a
r
c
h
(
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
)
,
 
(
O
k
(
3
_
0
0
0
)
,
 
2
_
9
9
9
,
 
v
e
c
!
[
1
_
0
2
4
,
 
2
_
0
4
8
]
)
)
;
}
/
/
/
 
R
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
 
g
o
a
l
,
 
a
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
 
t
y
p
e
 
m
a
y
 
b
e
 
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
s
t
r
u
c
t
 
R
e
f
u
s
e
d
G
o
a
l
 
{
 
 
 
 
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
:
 
b
o
o
l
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
 
R
e
f
u
s
e
d
G
o
a
l
 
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
a
n
d
i
d
a
t
e
)
 
=
 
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
A
*
 
a
s
k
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
"
)
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
O
k
(
i
f
 
c
a
n
d
i
d
a
t
e
 
=
=
 
s
e
l
f
.
g
o
a
l
 
{
 
7
 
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
 
 
 
 
 
 
 
 
s
e
l
f
.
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
 
 
 
 
}
}
/
/
/
 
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
:
 
i
t
s
/
/
/
 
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
 
f
i
n
d
s
 
n
o
 
r
o
u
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
 
e
n
d
i
n
g
 
b
e
s
i
d
e
 
i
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
 
a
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
e
n
d
_
i
t
s
_
r
o
u
t
e
_
b
e
s
i
d
e
_
a
_
r
e
f
u
s
e
d
_
g
o
a
l
(
)
 
{
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
n
e
w
(
4
,
 
1
)
;
 
 
 
 
l
e
t
 
r
o
u
t
e
 
=
 
|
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
|
 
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
 
R
e
f
u
s
e
d
G
o
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
g
o
a
l
:
 
(
3
,
 
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
}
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
(
 
 
 
 
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
(
0
,
 
0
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
,
 
 
 
 
 
 
 
 
 
 
 
 
(
3
,
 
0
)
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
e
n
t
r
y
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
p
a
t
h
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
a
t
h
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
s
t
e
p
|
 
(
s
t
e
p
.
r
x
,
 
s
t
e
p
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
o
u
t
e
(
f
a
l
s
e
)
,
 
O
k
(
v
e
c
!
[
(
0
,
 
0
)
,
 
(
1
,
 
0
)
,
 
(
2
,
 
0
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
_
e
q
!
(
r
o
u
t
e
(
t
r
u
e
)
,
 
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
)
;
}
/
/
/
 
A
 
t
u
b
e
 
e
d
g
e
 
c
o
s
t
s
 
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
 
t
o
 
t
h
e
 
t
u
b
e
'
s
 
e
x
i
t
,
/
/
/
 
C
h
e
b
y
s
h
e
v
 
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
`
)
,
 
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
u
b
e
'
s
 
p
a
t
h
.
 
T
h
i
s
/
/
/
 
o
n
e
 
w
i
n
d
s
 
t
e
n
 
s
t
e
p
s
 
t
o
 
a
n
 
e
x
i
t
 
t
h
r
e
e
 
c
e
l
l
s
 
a
w
a
y
,
 
s
o
 
g
o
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
 
i
t
/
/
/
 
(
3
.
0
,
 
t
h
e
n
 
1
.
0
0
2
 
t
o
 
t
h
e
 
g
o
a
l
)
 
b
e
a
t
s
 
w
a
l
k
i
n
g
 
(
a
b
o
u
t
 
4
.
0
0
8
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
 
a
_
t
u
b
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
s
_
t
h
e
_
c
e
l
l
s
_
t
o
_
i
t
s
_
e
x
i
t
_
n
o
t
_
i
t
s
_
p
a
t
h
_
l
e
n
g
t
h
(
)
 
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
 
 
 
 
f
o
r
 
y
 
i
n
 
0
.
.
3
 
{
 
 
 
 
 
 
 
 
f
o
r
 
x
 
i
n
 
0
.
.
5
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
s
.
p
u
s
h
(
m
a
k
e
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
x
,
 
y
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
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
 
5
;
 
/
/
 
(
0
,
 
1
)
 
 
 
 
c
e
l
l
s
[
s
t
a
r
t
_
i
d
x
]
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
T
u
n
n
e
l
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
 
 
 
 
c
e
l
l
s
[
s
t
a
r
t
_
i
d
x
]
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
 
=
 
S
o
m
e
(
T
u
b
e
I
d
(
0
)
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
_
w
i
t
h
_
t
u
b
e
s
(
 
 
 
 
 
 
 
 
5
,
 
 
 
 
 
 
 
 
3
,
 
 
 
 
 
 
 
 
c
e
l
l
s
,
 
 
 
 
 
 
 
 
v
e
c
!
[
T
u
b
e
F
a
c
t
:
:
e
x
p
l
i
c
i
t
(
(
0
,
 
1
)
,
 
(
3
,
 
1
)
,
 
2
,
 
v
e
c
!
[
2
;
 
1
0
]
)
]
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
p
a
t
h
 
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
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
(
0
,
 
1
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
,
 
 
 
 
 
 
 
 
(
4
,
 
1
)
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
:
 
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
&
g
r
i
d
)
)
 
 
 
 
 
 
 
 
}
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
 
t
h
e
 
t
u
b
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
_
e
q
!
(
 
 
 
 
 
 
 
 
p
a
t
h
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
s
t
e
p
|
 
(
s
t
e
p
.
r
x
,
 
s
t
e
p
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
,
 
 
 
 
 
 
 
 
[
(
0
,
 
1
)
,
 
(
3
,
 
1
)
,
 
(
4
,
 
1
)
]
 
 
 
 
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
 
A
S
t
a
r
 
h
a
s
 
n
o
 
r
o
u
t
e
 
f
o
r
 
a
 
g
o
a
l
 
i
n
 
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
l
l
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
 
t
e
s
t
_
f
i
n
d
_
p
a
t
h
_
s
a
m
e
_
c
e
l
l
_
h
a
s
_
n
o
_
r
o
u
t
e
(
)
 
{
 
 
 
 
l
e
t
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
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
 
p
a
t
h
:
 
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
 
=
 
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
&
g
r
i
d
,
 
(
5
,
 
5
)
,
 
(
5
,
 
5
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
p
a
t
h
,
 
N
o
n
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
 
t
e
s
t
_
p
a
t
h
_
s
t
e
p
_
c
o
u
n
t
_
c
h
e
b
y
s
h
e
v
_
o
p
e
n
_
g
r
i
d
(
)
 
{
 
 
 
 
/
/
 
W
i
t
h
 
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
 
a
n
d
 
a
 
E
u
c
l
i
d
e
a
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
,
 
t
h
e
 
o
p
t
i
m
a
l
 
s
t
e
p
 
 
 
 
/
/
 
c
o
u
n
t
 
f
r
o
m
 
(
s
x
,
s
y
)
 
t
o
 
(
g
x
,
g
y
)
 
o
n
 
a
n
 
o
p
e
n
 
g
r
i
d
 
i
s
 
m
a
x
(
|
d
x
|
,
 
|
d
y
|
)
.
 
 
 
 
/
/
 
P
a
t
h
 
l
e
n
g
t
h
 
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
 
s
t
a
r
t
 
c
e
l
l
,
 
s
o
 
i
t
 
e
q
u
a
l
s
 
c
h
e
b
y
s
h
e
v
 
+
 
1
.
 
 
 
 
l
e
t
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
2
0
,
 
2
0
)
;
 
 
 
 
t
y
p
e
 
C
a
s
e
 
=
 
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
,
 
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
 
u
s
i
z
e
)
;
 
 
 
 
l
e
t
 
c
a
s
e
s
:
 
&
[
C
a
s
e
]
 
=
 
&
[
 
 
 
 
 
 
 
 
(
(
0
,
 
0
)
,
 
(
5
,
 
0
)
,
 
6
)
,
 
 
 
 
/
/
 
p
u
r
e
 
c
a
r
d
i
n
a
l
:
 
5
 
E
 
s
t
e
p
s
 
-
>
 
6
 
c
e
l
l
s
 
 
 
 
 
 
 
 
(
(
0
,
 
0
)
,
 
(
0
,
 
7
)
,
 
8
)
,
 
 
 
 
/
/
 
p
u
r
e
 
c
a
r
d
i
n
a
l
:
 
7
 
S
 
s
t
e
p
s
 
-
>
 
8
 
c
e
l
l
s
 
 
 
 
 
 
 
 
(
(
0
,
 
0
)
,
 
(
4
,
 
4
)
,
 
5
)
,
 
 
 
 
/
/
 
p
u
r
e
 
d
i
a
g
o
n
a
l
:
 
4
 
S
E
 
s
t
e
p
s
 
-
>
 
5
 
c
e
l
l
s
 
 
 
 
 
 
 
 
(
(
0
,
 
0
)
,
 
(
5
,
 
3
)
,
 
6
)
,
 
 
 
 
/
/
 
m
i
x
e
d
:
 
m
a
x
(
5
,
3
)
 
=
 
5
 
-
>
 
6
 
c
e
l
l
s
 
 
 
 
 
 
 
 
(
(
0
,
 
0
)
,
 
(
7
,
 
2
)
,
 
8
)
,
 
 
 
 
/
/
 
m
i
x
e
d
:
 
m
a
x
(
7
,
2
)
 
=
 
7
 
-
>
 
8
 
c
e
l
l
s
 
 
 
 
 
 
 
 
(
(
1
0
,
 
1
0
)
,
 
(
3
,
 
1
5
)
,
 
8
)
,
 
/
/
 
b
o
t
h
 
a
x
e
s
 
n
o
n
z
e
r
o
,
 
d
x
=
7
 
d
y
=
5
 
-
>
 
8
 
c
e
l
l
s
 
 
 
 
]
;
 
 
 
 
f
o
r
 
&
(
s
t
a
r
t
,
 
g
o
a
l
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
l
e
n
)
 
i
n
 
c
a
s
e
s
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
a
t
h
 
=
 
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
&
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
 
g
o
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
n
o
 
p
a
t
h
 
f
o
r
 
{
:
?
}
-
>
{
:
?
}
"
,
 
s
t
a
r
t
,
 
g
o
a
l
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
 
 
 
 
 
 
 
 
 
 
 
 
p
a
t
h
.
l
e
n
(
)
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
l
e
n
,
 
 
 
 
 
 
 
 
 
 
 
 
"
p
a
t
h
 
{
:
?
}
-
>
{
:
?
}
 
e
x
p
e
c
t
e
d
 
{
}
 
c
e
l
l
s
,
 
g
o
t
 
{
}
:
 
{
:
?
}
"
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
,
 
 
 
 
 
 
 
 
 
 
 
 
g
o
a
l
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
l
e
n
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
t
h
.
l
e
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
t
h
 
 
 
 
 
 
 
 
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
p
a
t
h
.
f
i
r
s
t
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
,
 
S
o
m
e
(
s
t
a
r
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
_
e
q
!
(
p
a
t
h
.
l
a
s
t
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
,
 
S
o
m
e
(
g
o
a
l
)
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
 
t
e
s
t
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
c
e
l
l
_
b
r
i
d
g
e
_
h
e
l
p
e
r
s
(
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
 
t
r
u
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
 
1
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
 
4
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
,
 
S
o
m
e
(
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
,
 
 
 
 
 
 
 
 
4
 
 
 
 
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
)
,
 
 
 
 
 
 
 
 
1
 
 
 
 
)
;
 
 
 
 
l
e
t
 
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
 
2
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
 
2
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
,
 
S
o
m
e
(
2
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
,
 
 
 
 
 
 
 
 
2
 
 
 
 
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
 
t
e
s
t
_
f
i
n
d
_
p
a
t
h
_
a
r
o
u
n
d
_
o
b
s
t
a
c
l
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
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
1
0
,
 
1
0
)
;
 
 
 
 
/
/
 
B
u
i
l
d
 
a
 
w
a
l
l
 
f
r
o
m
 
(
3
,
0
)
 
t
o
 
(
3
,
8
)
,
 
l
e
a
v
i
n
g
 
a
 
g
a
p
 
a
t
 
(
3
,
9
)
.
 
 
 
 
f
o
r
 
y
 
i
n
 
0
.
.
9
 
{
 
 
 
 
 
 
 
 
g
r
i
d
.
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
3
,
 
y
,
 
t
r
u
e
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
p
a
t
h
:
 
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
 
=
 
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
&
g
r
i
d
,
 
(
1
,
 
5
)
,
 
(
5
,
 
5
)
)
;
 
 
 
 
l
e
t
 
p
a
t
h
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
 
p
a
t
h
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
h
o
u
l
d
 
f
i
n
d
 
p
a
t
h
 
a
r
o
u
n
d
 
w
a
l
l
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
*
p
a
t
h
.
f
i
r
s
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
n
o
n
-
e
m
p
t
y
"
)
,
 
(
1
,
 
5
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
*
p
a
t
h
.
l
a
s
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
n
o
n
-
e
m
p
t
y
"
)
,
 
(
5
,
 
5
)
)
;
 
 
 
 
/
/
 
P
a
t
h
 
m
u
s
t
 
a
v
o
i
d
 
c
o
l
u
m
n
 
3
,
 
r
o
w
s
 
0
-
8
.
 
 
 
 
f
o
r
 
&
(
x
,
 
y
)
 
i
n
 
&
p
a
t
h
 
{
 
 
 
 
 
 
 
 
i
f
 
x
 
=
=
 
3
 
{
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
y
 
>
=
 
9
,
 
"
P
a
t
h
 
m
u
s
t
 
n
o
t
 
c
r
o
s
s
 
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
s
 
a
t
 
(
3
,
{
}
)
"
,
 
y
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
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
 
t
e
s
t
_
f
i
n
d
_
p
a
t
h
_
a
f
t
e
r
_
a
n
o
t
h
e
r
_
s
e
a
r
c
h
_
i
g
n
o
r
e
s
_
i
t
s
_
c
l
o
s
e
d
_
c
e
l
l
s
(
)
 
{
 
 
 
 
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
 
k
e
e
p
s
 
i
t
s
 
b
u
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
 
s
e
a
r
c
h
e
s
.
 
A
 
s
e
a
r
c
h
 
 
 
 
/
/
 
o
n
 
a
 
b
i
g
g
e
r
 
m
a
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
 
b
i
g
g
e
r
,
 
a
n
d
 
t
h
e
 
w
a
y
 
b
a
c
k
 
r
u
n
s
 
t
h
r
o
u
g
h
 
c
e
l
l
s
 
 
 
 
/
/
 
t
h
e
 
w
a
y
 
t
h
e
r
e
 
c
l
o
s
e
d
;
 
n
e
i
t
h
e
r
 
m
a
y
 
r
e
a
c
h
 
a
 
l
a
t
e
r
 
s
e
a
r
c
h
.
 
 
 
 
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
&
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
n
e
w
(
4
0
,
 
4
0
)
,
 
(
0
,
 
0
)
,
 
(
3
9
,
 
3
9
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
o
p
e
n
-
m
a
p
 
r
o
u
t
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
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
1
0
,
 
1
0
)
;
 
 
 
 
f
o
r
 
y
 
i
n
 
0
.
.
9
 
{
 
 
 
 
 
 
 
 
g
r
i
d
.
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
3
,
 
y
,
 
t
r
u
e
)
;
 
 
 
 
}
 
 
 
 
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
&
g
r
i
d
,
 
(
1
,
 
5
)
,
 
(
5
,
 
5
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
S
h
o
u
l
d
 
f
i
n
d
 
p
a
t
h
 
a
r
o
u
n
d
 
w
a
l
l
"
)
;
 
 
 
 
l
e
t
 
b
a
c
k
 
=
 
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
&
g
r
i
d
,
 
(
5
,
 
5
)
,
 
(
1
,
 
5
)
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
 
=
 
s
t
d
:
:
t
h
r
e
a
d
:
:
s
c
o
p
e
(
|
s
c
o
p
e
|
 
{
 
 
 
 
 
 
 
 
s
c
o
p
e
 
 
 
 
 
 
 
 
 
 
 
 
.
s
p
a
w
n
(
|
|
 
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
&
g
r
i
d
,
 
(
5
,
 
5
)
,
 
(
1
,
 
5
)
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
j
o
i
n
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
f
r
e
s
h
-
w
o
r
k
s
p
a
c
e
 
s
e
a
r
c
h
"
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
!
(
b
a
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
,
 
"
S
h
o
u
l
d
 
f
i
n
d
 
t
h
e
 
w
a
y
 
b
a
c
k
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
b
a
c
k
,
 
f
r
e
s
h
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
 
t
e
s
t
_
f
i
n
d
_
p
a
t
h
_
n
o
_
p
a
t
h
_
e
x
i
s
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
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
1
0
,
 
1
0
)
;
 
 
 
 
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
l
y
 
w
a
l
l
 
o
f
f
 
t
h
e
 
r
i
g
h
t
 
s
i
d
e
.
 
 
 
 
f
o
r
 
y
 
i
n
 
0
.
.
1
0
 
{
 
 
 
 
 
 
 
 
g
r
i
d
.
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
5
,
 
y
,
 
t
r
u
e
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
p
a
t
h
:
 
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
 
=
 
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
&
g
r
i
d
,
 
(
0
,
 
0
)
,
 
(
9
,
 
9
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
p
a
t
h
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
,
 
"
S
h
o
u
l
d
 
f
i
n
d
 
n
o
 
p
a
t
h
 
t
h
r
o
u
g
h
 
c
o
m
p
l
e
t
e
 
w
a
l
l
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
 
t
e
s
t
_
f
i
n
d
_
p
a
t
h
_
b
l
o
c
k
e
d
_
s
t
a
r
t
_
f
i
n
d
s
_
p
a
t
h
_
t
h
r
o
u
g
h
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
n
e
i
g
h
b
o
r
s
(
)
 
{
 
 
 
 
/
/
 
M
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
 
A
*
:
 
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
 
m
a
y
 
b
e
 
b
l
o
c
k
e
d
 
(
e
.
g
.
 
 
 
 
/
/
 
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
 
a
f
t
e
r
 
u
n
d
o
c
k
)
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
s
 
n
o
r
m
a
l
l
y
;
 
i
f
 
a
n
y
 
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
 
w
a
l
k
a
b
l
e
,
 
a
 
p
a
t
h
 
c
a
n
 
b
e
 
f
o
u
n
d
.
 
 
 
 
l
e
t
 
m
u
t
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
1
0
,
 
1
0
)
;
 
 
 
 
g
r
i
d
.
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
5
,
 
5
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
 
p
a
t
h
:
 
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
 
=
 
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
&
g
r
i
d
,
 
(
5
,
 
5
)
,
 
(
8
,
 
5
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
 
 
 
 
 
 
 
 
p
a
t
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
,
 
 
 
 
 
 
 
 
"
B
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
 
w
i
t
h
 
w
a
l
k
a
b
l
e
 
n
e
i
g
h
b
o
r
s
 
s
h
o
u
l
d
 
f
i
n
d
 
a
 
p
a
t
h
"
 
 
 
 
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
 
p
a
t
h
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
 
 
 
 
 
 
 
 
p
a
t
h
.
f
i
r
s
t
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
,
 
 
 
 
 
 
 
 
S
o
m
e
(
(
5
,
 
5
)
)
,
 
 
 
 
 
 
 
 
"
p
a
t
h
 
s
t
a
r
t
s
 
a
t
 
s
t
a
r
t
 
c
e
l
l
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
p
a
t
h
.
l
a
s
t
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
,
 
S
o
m
e
(
(
8
,
 
5
)
)
,
 
"
p
a
t
h
 
e
n
d
s
 
a
t
 
g
o
a
l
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
p
a
t
h
.
l
e
n
(
)
 
>
=
 
2
,
 
"
p
a
t
h
 
h
a
s
 
a
t
 
l
e
a
s
t
 
s
t
a
r
t
 
+
 
g
o
a
l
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
 
t
e
s
t
_
f
i
n
d
_
p
a
t
h
_
b
l
o
c
k
e
d
_
s
t
a
r
t
_
a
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
_
b
l
o
c
k
e
d
_
r
e
t
u
r
n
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
 
N
e
g
a
t
i
v
e
 
c
a
s
e
:
 
i
f
 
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
 
i
s
 
b
l
o
c
k
e
d
 
A
N
D
 
a
l
l
 
8
 
n
e
i
g
h
b
o
r
s
 
a
r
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
,
 
A
*
 
e
x
h
a
u
s
t
s
 
i
t
s
 
o
p
e
n
 
s
e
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
s
 
N
o
n
e
.
 
 
 
 
l
e
t
 
m
u
t
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
1
0
,
 
1
0
)
;
 
 
 
 
g
r
i
d
.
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
5
,
 
5
,
 
t
r
u
e
)
;
 
 
 
 
g
r
i
d
.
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
4
,
 
4
,
 
t
r
u
e
)
;
 
 
 
 
g
r
i
d
.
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
5
,
 
4
,
 
t
r
u
e
)
;
 
 
 
 
g
r
i
d
.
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
6
,
 
4
,
 
t
r
u
e
)
;
 
 
 
 
g
r
i
d
.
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
4
,
 
5
,
 
t
r
u
e
)
;
 
 
 
 
g
r
i
d
.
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
6
,
 
5
,
 
t
r
u
e
)
;
 
 
 
 
g
r
i
d
.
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
4
,
 
6
,
 
t
r
u
e
)
;
 
 
 
 
g
r
i
d
.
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
5
,
 
6
,
 
t
r
u
e
)
;
 
 
 
 
g
r
i
d
.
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
6
,
 
6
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
 
p
a
t
h
:
 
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
 
=
 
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
&
g
r
i
d
,
 
(
5
,
 
5
)
,
 
(
8
,
 
5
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
 
 
 
 
 
 
 
 
p
a
t
h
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
,
 
 
 
 
 
 
 
 
"
B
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
 
w
i
t
h
 
a
l
l
 
n
e
i
g
h
b
o
r
s
 
b
l
o
c
k
e
d
 
s
h
o
u
l
d
 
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
 
t
e
s
t
_
f
i
n
d
_
p
a
t
h
_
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
r
e
t
u
r
n
s
_
p
a
t
h
_
t
o
_
a
d
j
a
c
e
n
t
_
c
e
l
l
(
)
 
{
 
 
 
 
/
/
 
A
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
 
d
o
e
s
 
n
o
t
 
a
b
o
r
t
 
t
h
e
 
s
e
a
r
c
h
.
 
g
a
m
e
m
d
 
r
u
n
s
 
i
t
,
 
a
n
d
 
 
 
 
/
/
 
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
 
h
a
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
 
g
o
a
l
 
a
s
 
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
 
i
t
 
 
 
 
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
 
l
o
o
p
 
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
h
e
 
p
a
t
h
 
t
o
 
t
h
a
t
 
a
d
j
a
c
e
n
t
 
c
e
l
l
.
 
 
 
 
l
e
t
 
m
u
t
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
1
0
,
 
1
0
)
;
 
 
 
 
g
r
i
d
.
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
5
,
 
5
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
 
p
a
t
h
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
&
g
r
i
d
,
 
(
0
,
 
0
)
,
 
(
5
,
 
5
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
 
m
u
s
t
 
s
t
i
l
l
 
p
r
o
d
u
c
e
 
t
h
e
 
p
a
t
h
 
t
o
 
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
 
i
t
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
p
a
t
h
.
l
e
n
(
)
 
>
=
 
2
,
 
"
p
a
t
h
 
m
u
s
t
 
c
o
n
t
a
i
n
 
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
p
a
t
h
[
0
]
,
 
(
0
,
 
0
)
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
 
*
p
a
t
h
.
l
a
s
t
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
n
e
!
(
l
a
s
t
,
 
(
5
,
 
5
)
,
 
"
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
 
g
o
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
 
 
 
 
 
 
 
 
l
a
s
t
.
0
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
5
)
 
<
=
 
1
 
&
&
 
l
a
s
t
.
1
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
5
)
 
<
=
 
1
,
 
 
 
 
 
 
 
 
"
p
a
t
h
 
m
u
s
t
 
e
n
d
 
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
 
g
o
a
l
,
 
e
n
d
e
d
 
a
t
 
{
l
a
s
t
:
?
}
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
 
t
e
s
t
_
f
i
n
d
_
p
a
t
h
_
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
a
d
j
a
c
e
n
t
_
t
o
_
s
t
a
r
t
_
f
a
i
l
s
(
)
 
{
 
 
 
 
/
/
 
T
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
 
 
 
 
/
/
 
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
 
(
n
o
d
e
 
d
e
p
t
h
 
>
=
 
2
)
.
 
A
 
m
o
v
e
r
 
a
l
r
e
a
d
y
 
s
t
a
n
d
i
n
g
 
n
e
x
t
 
t
o
 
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
 
c
e
l
l
 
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
e
t
s
 
n
o
 
p
a
t
h
 
a
t
 
a
l
l
.
 
 
 
 
l
e
t
 
m
u
t
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
1
0
,
 
1
0
)
;
 
 
 
 
g
r
i
d
.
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
5
,
 
5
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
 
p
a
t
h
:
 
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
 
=
 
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
&
g
r
i
d
,
 
(
4
,
 
4
)
,
 
(
5
,
 
5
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
 
 
 
 
 
 
 
 
p
a
t
h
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
,
 
 
 
 
 
 
 
 
"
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
u
t
r
i
g
h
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
 
t
e
s
t
_
f
i
n
d
_
p
a
t
h
_
d
i
a
g
o
n
a
l
_
c
o
r
n
e
r
_
c
u
t
t
i
n
g
_
a
l
l
o
w
e
d
(
)
 
{
 
 
 
 
/
/
 
g
a
m
e
m
d
 
p
a
r
i
t
y
:
 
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
a
l
l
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
 
o
n
l
y
 
o
n
 
t
h
e
 
 
 
 
/
/
 
d
i
a
g
o
n
a
l
 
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
 
d
o
e
s
 
N
O
T
 
v
a
l
i
d
a
t
e
 
t
h
e
 
t
w
o
 
f
l
a
n
k
i
n
g
 
c
a
r
d
i
n
a
l
 
 
 
 
/
/
 
c
e
l
l
s
.
 
U
n
i
t
s
 
m
a
y
 
"
c
l
i
p
"
 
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
s
 
a
t
 
a
 
c
o
r
n
e
r
.
 
 
 
 
/
/
 
S
e
e
 
P
A
T
H
F
I
N
D
I
N
G
_
A
S
T
A
R
_
G
H
I
D
R
A
_
R
E
P
O
R
T
.
m
d
 
§
4
.
3
 
+
 
 
 
 
/
/
 
P
A
T
H
F
I
N
D
I
N
G
_
C
E
L
L
_
E
N
T
R
Y
_
V
E
R
I
F
I
C
A
T
I
O
N
_
R
E
P
O
R
T
.
m
d
 
§
6
.
2
.
 
 
 
 
l
e
t
 
m
u
t
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
n
e
w
(
5
,
 
5
)
;
 
 
 
 
g
r
i
d
.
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
1
,
 
0
,
 
t
r
u
e
)
;
 
 
 
 
g
r
i
d
.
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
0
,
 
1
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
 
p
a
t
h
:
 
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
 
=
 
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
&
g
r
i
d
,
 
(
0
,
 
0
)
,
 
(
1
,
 
1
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
 
 
 
 
 
 
 
 
p
a
t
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
,
 
 
 
 
 
 
 
 
"
D
i
a
g
o
n
a
l
 
(
0
,
0
)
-
>
(
1
,
1
)
 
m
u
s
t
 
b
e
 
r
e
a
c
h
a
b
l
e
 
e
v
e
n
 
w
h
e
n
 
b
o
t
h
 
f
l
a
n
k
i
n
g
 
c
a
r
d
i
n
a
l
s
 
a
r
e
 
b
l
o
c
k
e
d
"
 
 
 
 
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
 
p
a
t
h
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
p
a
t
h
.
f
i
r
s
t
(
)
,
 
S
o
m
e
(
&
(
0
,
 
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
p
a
t
h
.
l
a
s
t
(
)
,
 
S
o
m
e
(
&
(
1
,
 
1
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
2
_
a
s
t
a
r
_
a
l
l
o
w
s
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
l
e
g
a
l
_
b
r
i
d
g
e
_
d
i
a
g
o
n
a
l
_
w
i
t
h
_
m
i
s
s
i
n
g
_
f
l
a
n
k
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
 
n
e
v
e
r
 
w
r
i
t
t
e
n
,
 
s
o
 
 
 
 
/
/
 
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
 
n
e
v
e
r
 
c
o
n
s
u
l
t
s
 
t
h
e
 
t
w
o
 
c
a
r
d
i
n
a
l
 
b
r
i
d
g
e
 
f
l
a
n
k
s
.
 
 
 
 
/
/
 
B
a
y
O
P
i
g
s
 
h
a
s
 
t
h
i
s
 
s
t
o
c
k
-
s
h
a
p
e
d
 
e
n
t
r
y
 
a
t
 
(
1
1
2
,
1
3
4
)
-
>
(
1
1
3
,
1
3
5
)
:
 
t
h
e
 
s
t
a
r
t
 
 
 
 
/
/
 
a
n
d
 
e
a
s
t
 
f
l
a
n
k
 
a
r
e
 
l
e
v
e
l
-
5
 
g
r
o
u
n
d
,
 
w
h
i
l
e
 
t
h
e
 
s
o
u
t
h
 
f
l
a
n
k
 
a
n
d
 
d
i
a
g
o
n
a
l
 
 
 
 
/
/
 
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
r
e
 
l
e
v
e
l
-
1
 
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
 
s
t
a
m
p
e
d
 
b
y
 
B
R
I
D
G
E
2
.
 
 
 
 
l
e
t
 
m
u
t
 
g
r
i
d
 
=
 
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
n
e
w
(
2
,
 
2
)
;
 
 
 
 
g
r
i
d
.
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
0
,
 
0
,
 
5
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
;
 
 
 
 
g
r
i
d
.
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
1
,
 
0
,
 
5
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
;
 
 
 
 
g
r
i
d
.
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
0
,
 
1
,
 
1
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
;
 
 
 
 
g
r
i
d
.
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
1
,
 
1
,
 
1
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
;
 
 
 
 
l
e
t
 
p
a
t
h
 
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
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
(
0
,
 
0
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
,
 
 
 
 
 
 
 
 
(
1
,
 
1
)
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
&
g
r
i
d
)
)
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
l
e
g
a
l
 
b
r
i
d
g
e
 
d
i
a
g
o
n
a
l
 
m
u
s
t
 
r
e
m
a
i
n
 
t
r
a
v
e
r
s
a
b
l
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
_
e
q
!
(
 
 
 
 
 
 
 
 
p
a
t
h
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
s
t
e
p
|
 
(
s
t
e
p
.
r
x
,
 
s
t
e
p
.
r
y
,
 
s
t
e
p
.
l
a
y
e
r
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
,
 
 
 
 
 
 
 
 
v
e
c
!
[
(
0
,
 
0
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
)
,
 
(
1
,
 
1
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
,
]
,
 
 
 
 
 
 
 
 
"
m
i
s
s
i
n
g
 
c
a
r
d
i
n
a
l
 
b
r
i
d
g
e
 
f
l
a
n
k
 
m
u
s
t
 
n
o
t
 
f
o
r
c
e
 
a
 
d
e
t
o
u
r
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
 
t
e
s
t
_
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
)
 
{
 
 
 
 
l
e
t
 
m
u
t
 
g
r
i
d
 
=
 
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
n
e
w
(
1
0
,
 
1
0
)
;
 
 
 
 
/
/
 
A
l
l
 
c
e
l
l
s
 
s
h
o
u
l
d
 
b
e
 
w
a
l
k
a
b
l
e
 
i
n
i
t
i
a
l
l
y
.
 
 
 
 
a
s
s
e
r
t
!
(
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
3
,
 
3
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
4
,
 
4
)
)
;
 
 
 
 
/
/
 
B
l
o
c
k
 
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
 
a
t
 
(
3
,
 
3
)
.
 
 
 
 
g
r
i
d
.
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
3
,
 
3
,
 
&
"
2
x
2
"
.
i
n
t
o
(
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
3
,
 
3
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
4
,
 
3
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
3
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
!
(
!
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
4
,
 
4
)
)
;
 
 
 
 
/
/
 
A
d
j
a
c
e
n
t
 
c
e
l
l
s
 
r
e
m
a
i
n
 
w
a
l
k
a
b
l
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
2
,
 
3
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
5
,
 
3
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
a
r
e
f
n
_
f
o
o
t
p
r
i
n
t
_
l
e
a
v
e
s
_
d
o
c
k
_
p
a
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
(
)
 
{
 
 
 
 
l
e
t
 
m
u
t
 
g
r
i
d
 
=
 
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
n
e
w
(
3
2
,
 
3
2
)
;
 
 
 
 
g
r
i
d
.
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
1
0
,
 
1
0
,
 
&
"
4
x
3
"
.
i
n
t
o
(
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
1
3
,
 
1
1
)
,
 
 
 
 
 
 
 
 
"
b
a
s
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
 
s
h
o
u
l
d
 
b
l
o
c
k
 
t
h
e
 
d
o
c
k
 
p
a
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
9
,
 
1
0
)
,
 
 
 
 
 
 
 
 
"
A
d
d
O
c
c
u
p
y
1
=
-
1
,
0
 
i
s
 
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
 
o
n
l
y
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
9
,
 
9
)
,
 
 
 
 
 
 
 
 
"
A
d
d
O
c
c
u
p
y
2
=
-
1
,
-
1
 
i
s
 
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
 
o
n
l
y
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
!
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
1
0
,
 
1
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
!
(
!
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
1
3
,
 
1
2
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
a
r
e
f
n
_
b
i
b
_
s
t
a
t
i
c
_
b
l
o
c
k
e
r
s
_
o
n
l
y
_
r
e
l
a
x
_
e
a
s
t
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
 
m
u
t
 
g
r
i
d
 
=
 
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
n
e
w
(
3
2
,
 
3
2
)
;
 
 
 
 
g
r
i
d
.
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
1
0
,
 
1
0
,
 
&
"
4
x
3
"
.
i
n
t
o
(
)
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
1
0
,
 
1
1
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
1
2
,
 
1
1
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
1
3
,
 
1
1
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
9
,
 
1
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
 
t
e
s
t
_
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
u
s
e
s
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
b
l
o
c
k
i
n
g
_
f
l
a
g
s
(
)
 
{
 
 
 
 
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
 
 
 
 
 
 
 
 
2
,
 
 
 
 
 
 
 
 
2
,
 
 
 
 
 
 
 
 
v
e
c
!
[
 
 
 
 
 
 
 
 
 
 
 
 
m
a
k
e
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
0
,
 
0
)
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
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
_
b
l
o
c
k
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
a
k
e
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
1
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
:
 
t
r
u
e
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
:
 
S
o
m
e
(
1
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
a
k
e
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
0
,
 
1
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
_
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
I
M
P
A
S
S
A
B
L
E
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
a
k
e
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
1
,
 
1
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
]
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
 
 
 
a
s
s
e
r
t
!
(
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
0
,
 
0
)
,
 
"
C
l
e
a
r
 
l
a
n
d
 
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
"
)
;
 
 
 
 
/
/
 
W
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
r
e
 
P
a
t
h
G
r
i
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
:
 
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
 
 
 
 
/
/
 
l
a
n
d
 
r
o
w
.
 
 
 
 
a
s
s
e
r
t
!
(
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
1
,
 
0
)
,
 
"
W
a
t
e
r
 
i
s
 
P
a
t
h
G
r
i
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
!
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
0
,
 
1
)
,
 
"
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
 
b
l
o
c
k
s
 
a
l
l
 
u
n
i
t
s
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
!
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
1
,
 
1
)
,
 
"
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
 
a
l
l
 
u
n
i
t
s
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
 
t
e
s
t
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
_
r
e
b
u
i
l
d
_
c
l
o
s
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
(
)
 
{
 
 
 
 
/
/
 
F
i
v
e
 
c
e
l
l
s
:
 
l
a
n
d
(
h
=
4
)
 
→
 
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
 
→
 
d
e
c
k
 
o
v
e
r
 
w
a
t
e
r
 
→
 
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
 
→
 
l
a
n
d
(
h
=
4
)
.
 
 
 
 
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
 
 
 
 
 
 
 
 
5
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
m
a
k
e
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
0
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
4
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
B
i
n
a
r
y
 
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
s
 
c
a
r
r
y
 
b
o
t
h
 
0
x
1
0
0
 
a
n
d
 
0
x
2
0
0
:
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
y
 
a
r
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
,
 
n
o
t
 
r
a
m
p
 
m
e
t
a
d
a
t
a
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
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
a
k
e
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
1
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
_
b
l
o
c
k
e
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
_
b
l
o
c
k
e
d
:
 
t
r
u
e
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
 
0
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
 
4
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
:
 
t
r
u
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
a
k
e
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
2
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
4
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
a
k
e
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
3
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
m
a
k
e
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
4
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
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
;
 
 
 
 
/
/
 
L
e
g
a
c
y
 
d
e
c
k
s
 
(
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
)
 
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
 
w
h
i
l
e
 
t
h
e
i
r
 
+
4
4
 
i
d
e
n
t
i
t
y
 
d
e
c
o
d
e
s
.
 
 
 
 
l
e
t
 
m
u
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
:
:
n
e
w
(
5
,
 
1
)
;
 
 
 
 
f
o
r
 
r
x
 
i
n
 
1
.
.
=
3
 
{
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
s
.
c
e
l
l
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
r
x
,
 
0
)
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
 
=
 
S
o
m
e
(
0
x
1
8
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
i
n
t
a
c
t
_
g
r
i
d
 
=
 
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
&
t
e
r
r
a
i
n
,
 
S
o
m
e
(
&
o
v
e
r
l
a
y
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
 
 
 
 
 
 
 
 
i
n
t
a
c
t
_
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
2
,
 
0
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
,
 
 
 
 
 
 
 
 
"
i
n
t
a
c
t
 
d
e
c
k
 
s
t
a
y
s
 
o
p
e
n
 
o
n
 
t
h
e
 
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
"
 
 
 
 
)
;
 
 
 
 
/
/
 
D
e
s
t
r
o
y
 
o
n
l
y
 
t
h
e
 
b
o
d
y
 
c
e
l
l
 
(
r
x
=
2
)
 
w
i
t
h
 
4
7
E
0
4
0
'
s
 
d
e
s
t
r
o
y
e
d
 
s
t
a
m
p
:
 
s
t
a
t
e
 
 
 
 
/
/
 
0
,
 
b
i
t
0
x
1
0
0
 
c
l
e
a
r
 
a
n
d
 
b
i
t
0
x
4
0
0
 
s
e
t
.
 
T
h
e
 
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
 
s
t
a
t
e
.
 
 
 
 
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
2
,
 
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
D
E
S
T
R
O
Y
E
D
_
O
R
_
R
A
M
P
;
 
 
 
 
o
v
e
r
l
a
y
s
.
c
e
l
l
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
2
,
 
0
)
.
o
v
e
r
l
a
y
_
d
a
t
a
 
=
 
0
;
 
 
 
 
l
e
t
 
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
g
r
i
d
 
=
 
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
&
t
e
r
r
a
i
n
,
 
S
o
m
e
(
&
o
v
e
r
l
a
y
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
2
,
 
0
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
,
 
 
 
 
 
 
 
 
"
t
h
e
 
r
e
b
u
i
l
d
 
c
l
o
s
e
s
 
t
h
e
 
d
e
s
t
r
o
y
e
d
 
d
e
c
k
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
 
t
e
s
t
_
p
a
t
h
c
e
l
l
_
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
_
p
r
e
s
e
r
v
e
d
_
f
o
r
_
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
s
_
a
c
r
o
s
s
_
r
e
b
u
i
l
d
(
)
 
{
 
 
 
 
/
/
 
A
f
t
e
r
 
t
h
e
 
G
7
 
f
i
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
 
f
o
r
 
p
a
s
s
-
4
 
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
s
 
 
 
 
/
/
 
(
r
x
=
1
,
 
r
x
=
3
)
 
m
u
s
t
 
s
t
a
y
 
t
r
u
e
 
a
c
r
o
s
s
 
e
v
e
r
y
 
P
a
t
h
G
r
i
d
 
r
e
b
u
i
l
d
 
d
r
i
v
e
n
 
b
y
 
 
 
 
/
/
 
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
.
 
 
 
 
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
 
 
 
 
 
 
 
 
5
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
m
a
k
e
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
0
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
4
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
a
k
e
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
1
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
_
b
l
o
c
k
e
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
_
b
l
o
c
k
e
d
:
 
t
r
u
e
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
 
0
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
 
4
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
:
 
t
r
u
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
a
k
e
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
2
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
4
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
a
k
e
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
3
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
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
m
a
k
e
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
4
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
]
,
 
 
 
 
)
;
 
 
 
 
/
/
 
M
u
l
t
i
p
l
e
 
r
e
b
u
i
l
d
s
:
 
i
n
 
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
a
c
h
 
f
i
r
e
s
 
f
r
o
m
 
a
 
n
o
n
-
b
r
i
d
g
e
 
e
v
e
n
t
 
 
 
 
/
/
 
(
u
n
i
t
 
s
p
a
w
n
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
 
c
h
a
n
g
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
 
s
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
 
 
 
 
f
o
r
 
_
 
i
n
 
0
.
.
3
 
{
 
 
 
 
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
&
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
;
 
 
 
 
 
 
 
 
l
e
t
 
p
c
1
 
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
1
,
 
0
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
 
c
e
l
l
 
e
x
i
s
t
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
p
c
3
 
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
3
,
 
0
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
 
c
e
l
l
 
e
x
i
s
t
s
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
 
 
 
 
 
 
 
 
 
 
 
 
p
c
1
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
 
 
 
 
 
 
 
 
 
 
 
 
"
r
x
=
1
 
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
 
m
u
s
t
 
r
e
m
a
i
n
 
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
 
 
 
 
 
 
 
 
 
 
 
 
p
c
3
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
 
 
 
 
 
 
 
 
 
 
 
 
"
r
x
=
3
 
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
 
m
u
s
t
 
r
e
m
a
i
n
 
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
 
 
 
 
 
 
 
 
 
 
 
 
p
c
1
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
,
 
 
 
 
 
 
 
 
 
 
 
 
"
r
x
=
1
 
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
 
m
u
s
t
 
r
e
m
a
i
n
 
a
 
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
 
 
 
 
 
 
 
 
 
 
 
 
p
c
3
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
,
 
 
 
 
 
 
 
 
 
 
 
 
"
r
x
=
3
 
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
 
m
u
s
t
 
r
e
m
a
i
n
 
a
 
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
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
}
/
/
 
N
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
 
a
n
d
 
l
i
s
t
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
 
g
o
l
d
e
n
s
 
l
i
v
e
 
i
n
 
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
;
 
t
h
e
/
/
 
c
l
a
s
s
'
s
 
h
e
i
g
h
t
,
 
b
r
i
d
g
e
 
a
n
d
 
t
u
b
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
 
(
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
)
 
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
/
/
 
w
i
t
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
 
r
o
w
s
 
i
n
 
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
'
s
 
`
u
n
i
t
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
`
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
 
t
e
s
t
_
e
n
c
o
d
e
_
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
_
m
a
x
_
m
a
p
(
)
 
{
 
 
 
 
/
/
 
5
1
2
x
5
1
2
 
=
 
2
6
2
1
4
4
 
c
e
l
l
s
 
—
 
m
u
s
t
 
n
o
t
 
c
o
l
l
i
d
e
 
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
 
b
i
t
 
(
1
 
<
<
 
2
0
 
=
 
1
0
4
8
5
7
6
)
 
 
 
 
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
2
6
2
1
4
3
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
 
(
i
d
x
,
 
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
i
d
x
,
 
2
6
2
1
4
3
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
b
r
i
d
g
e
)
;
}
f
n
 
m
a
k
e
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
r
x
,
 
r
y
)
 
 
 
 
}
}
/
/
/
 
[
`
f
i
n
d
_
p
a
t
h
`
]
 
w
i
t
h
 
t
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
/
/
/
 
e
d
g
e
s
.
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
_
o
v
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
:
 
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
 
 
 
 
 
 
 
 
}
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
f
n
 
i
n
f
a
n
t
r
y
_
u
n
d
e
r
_
s
p
a
n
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
 
f
o
o
t
_
c
o
s
t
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
 
 
 
 
 
 
 
 
l
e
v
e
l
:
 
2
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
:
 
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
t
e
s
t
_
s
p
e
e
d
_
p
e
r
c
e
n
t
(
f
o
o
t
_
c
o
s
t
)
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
,
 
 
 
 
 
 
 
 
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
 
6
,
 
 
 
 
 
 
 
 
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
C
e
l
l
F
a
c
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
a
w
_
f
l
a
g
s
:
 
0
x
1
0
0
 
|
 
i
f
 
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
 
0
x
2
0
0
 
}
 
e
l
s
e
 
{
 
0
 
}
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
,
 
 
 
 
 
 
 
 
.
.
m
a
k
e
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
r
x
,
 
0
)
 
 
 
 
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
 
i
n
f
a
n
t
r
y
_
u
n
d
e
r
_
s
p
a
n
_
a
s
t
a
r
_
k
e
e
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
(
)
 
{
 
 
 
 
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
 
 
 
 
 
 
 
 
8
,
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
(
0
.
.
8
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
x
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
(
2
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
x
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
n
f
a
n
t
r
y
_
u
n
d
e
r
_
s
p
a
n
_
c
e
l
l
(
x
,
 
1
0
0
,
 
x
 
!
=
 
2
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
v
e
l
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
a
k
e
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
x
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
c
e
l
l
s
(
 
 
 
 
 
 
 
 
(
0
.
.
8
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
x
|
 
b
r
i
d
g
e
_
t
e
s
t
_
c
e
l
l
(
2
,
 
(
2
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
x
)
,
 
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
x
)
,
 
0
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
,
 
 
 
 
 
 
 
 
8
,
 
 
 
 
 
 
 
 
1
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
z
o
n
e
s
 
=
 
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
:
:
n
e
w
(
2
)
.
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
z
o
n
e
_
i
d
s
(
v
e
c
!
[
1
,
 
1
,
 
2
,
 
2
,
 
2
,
 
2
,
 
1
,
 
1
]
,
 
8
,
 
1
)
;
 
 
 
 
l
e
t
 
c
o
u
n
t
s
 
=
 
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
:
:
n
e
w
(
8
,
 
1
)
;
 
 
 
 
f
o
r
 
i
n
c
l
u
d
e
_
u
n
d
e
r
_
s
p
a
n
 
i
n
 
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
 
i
f
 
i
n
c
l
u
d
e
_
u
n
d
e
r
_
s
p
a
n
 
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
:
:
f
r
o
m
_
i
t
e
r
(
[
1
,
 
2
]
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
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
:
:
f
r
o
m
_
i
t
e
r
(
[
1
]
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
p
a
t
h
 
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
 
 
 
 
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
(
0
,
 
0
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
,
 
 
 
 
 
 
 
 
 
 
 
 
(
7
,
 
0
)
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
:
 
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
 
S
o
m
e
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
z
o
n
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
a
r
k
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
c
o
u
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
[
]
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
&
g
r
i
d
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
i
f
 
i
n
c
l
u
d
e
_
u
n
d
e
r
_
s
p
a
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
p
a
t
h
 
=
 
p
a
t
h
.
e
x
p
e
c
t
(
"
m
a
r
k
e
d
 
g
r
o
u
n
d
 
c
o
r
r
i
d
o
r
 
m
u
s
t
 
c
r
o
s
s
 
a
l
l
 
f
o
u
r
 
s
p
a
n
 
l
a
n
e
s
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
p
a
t
h
.
l
e
n
(
)
,
 
8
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
p
a
t
h
.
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
s
t
e
p
|
 
s
t
e
p
.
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
G
r
o
u
n
d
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
(
p
a
t
h
.
l
a
s
t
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
r
x
,
 
p
a
t
h
.
l
a
s
t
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
r
y
)
,
 
(
7
,
 
0
)
)
;
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
t
h
.
i
s
_
e
r
r
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
a
 
s
p
a
n
 
m
u
s
t
 
n
o
t
 
b
y
p
a
s
s
 
t
h
e
 
g
r
o
u
n
d
 
h
i
e
r
a
r
c
h
y
 
f
i
l
t
e
r
"
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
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
 
a
_
h
e
i
g
h
t
_
c
h
a
n
g
e
_
c
o
s
t
s
_
t
h
e
_
s
a
m
e
_
a
s
_
a
_
f
l
a
t
_
s
t
e
p
(
)
 
{
 
 
 
 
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
 
h
a
s
 
n
o
 
h
e
i
g
h
t
,
 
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
 
o
r
 
r
a
m
p
 
 
 
 
/
/
 
t
e
r
m
,
 
a
n
d
 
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
 
@
 
0
x
0
0
4
2
9
A
9
0
'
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
 
l
e
v
e
l
 
 
 
 
/
/
 
b
y
t
e
 
+
0
x
1
1
B
 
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
.
 
A
 
r
a
m
p
 
s
t
e
p
 
m
u
s
t
 
 
 
 
/
/
 
t
h
e
r
e
f
o
r
e
 
c
o
s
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
e
 
s
t
e
p
.
 
 
 
 
/
/
 
 
 
 
/
/
 
R
o
w
 
y
=
1
 
r
i
s
e
s
 
t
o
 
l
e
v
e
l
 
1
 
i
n
 
i
t
s
 
m
i
d
d
l
e
 
t
h
r
e
e
 
c
e
l
l
s
;
 
r
o
w
 
y
=
0
 
s
t
a
y
s
 
f
l
a
t
.
 
 
 
 
/
/
 
S
t
r
a
i
g
h
t
 
a
l
o
n
g
 
y
=
1
 
i
s
 
f
o
u
r
 
s
t
e
p
s
 
c
r
o
s
s
i
n
g
 
f
o
u
r
 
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
s
 
(
u
p
,
 
l
e
v
e
l
,
 
 
 
 
/
/
 
l
e
v
e
l
,
 
d
o
w
n
)
;
 
t
h
e
 
y
=
0
 
d
e
t
o
u
r
 
i
s
 
a
l
s
o
 
f
o
u
r
 
s
t
e
p
s
 
b
u
t
 
e
n
t
i
r
e
l
y
 
f
l
a
t
.
 
U
n
d
e
r
 
a
 
 
 
 
/
/
 
×
4
 
h
e
i
g
h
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
 
t
h
e
 
s
t
r
a
i
g
h
t
 
r
u
n
 
c
o
s
t
 
1
3
 
s
t
e
p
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
 
d
e
t
o
u
r
'
s
 
 
 
 
/
/
 
4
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
 
t
o
o
k
 
t
h
e
 
d
e
t
o
u
r
.
 
 
 
 
l
e
t
 
b
u
i
l
d
 
=
 
|
r
a
i
s
e
d
:
 
b
o
o
l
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
s
 
=
 
V
e
c
:
:
w
i
t
h
_
c
a
p
a
c
i
t
y
(
1
0
)
;
 
 
 
 
 
 
 
 
f
o
r
 
r
y
 
i
n
 
0
.
.
2
u
1
6
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
r
x
 
i
n
 
0
.
.
5
u
1
6
 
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
 
m
a
k
e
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
r
x
,
 
r
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
r
a
i
s
e
d
 
&
&
 
r
y
 
=
=
 
1
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
(
1
.
.
=
3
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
r
x
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
±
1
 
s
t
e
p
 
i
s
 
l
e
g
a
l
 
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
 
*
l
o
w
e
r
*
 
c
e
l
l
 
i
s
 
a
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
r
a
m
p
,
 
s
o
 
t
h
e
 
t
w
o
 
c
e
l
l
s
 
f
l
a
n
k
i
n
g
 
t
h
e
 
r
i
s
e
 
c
a
r
r
y
 
o
n
e
.
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
 
=
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
s
.
p
u
s
h
(
c
e
l
l
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
5
,
 
2
,
 
c
e
l
l
s
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
r
o
u
t
e
 
=
 
|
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
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
 
 
 
 
 
 
 
f
i
n
d
_
p
a
t
h
_
o
v
e
r
(
&
g
r
i
d
,
 
t
e
r
r
a
i
n
,
 
(
0
,
 
1
)
,
 
(
4
,
 
1
)
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
f
l
a
t
 
=
 
b
u
i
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
 
 
 
 
l
e
t
 
r
a
i
s
e
d
 
=
 
b
u
i
l
d
(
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
_
e
q
!
(
 
 
 
 
 
 
 
 
r
a
i
s
e
d
.
c
e
l
l
(
2
,
 
1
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
a
i
s
e
d
 
c
e
l
l
"
)
.
l
e
v
e
l
,
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
"
p
r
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
:
 
t
h
e
 
s
t
r
i
p
 
r
e
a
l
l
y
 
i
s
 
r
a
i
s
e
d
"
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
f
l
a
t
_
p
a
t
h
 
=
 
r
o
u
t
e
(
&
f
l
a
t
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
 
r
o
u
t
e
 
e
x
i
s
t
s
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
 
 
 
 
 
 
 
 
r
o
u
t
e
(
&
r
a
i
s
e
d
)
,
 
 
 
 
 
 
 
 
S
o
m
e
(
f
l
a
t
_
p
a
t
h
)
,
 
 
 
 
 
 
 
 
"
a
 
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
 
m
u
s
t
 
n
o
t
 
c
h
a
n
g
e
 
t
h
e
 
r
o
u
t
e
"
,
 
 
 
 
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
 
p
a
t
h
_
g
r
i
d
_
p
r
e
s
e
r
v
e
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
m
e
t
a
d
a
t
a
(
)
 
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
 
m
a
k
e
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
0
,
 
0
)
;
 
 
 
 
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
T
u
n
n
e
l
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
 
=
 
S
o
m
e
(
T
u
b
e
I
d
(
7
)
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
1
,
 
1
,
 
v
e
c
!
[
c
e
l
l
]
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
0
,
 
0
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
p
a
t
h
 
c
e
l
l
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
p
a
t
h
_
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
 
S
o
m
e
(
T
u
b
e
I
d
(
7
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
p
a
t
h
_
c
e
l
l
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
 
a
s
t
a
r
_
u
s
e
s
_
e
x
p
l
i
c
i
t
_
n
o
n
z
e
r
o
_
t
u
b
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
 
m
u
t
 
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
_
>
 
=
 
(
0
.
.
5
)
.
m
a
p
(
|
x
|
 
m
a
k
e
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
x
,
 
0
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
 
 
 
 
c
e
l
l
s
[
0
]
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
T
u
n
n
e
l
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
 
 
 
 
c
e
l
l
s
[
0
]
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
 
=
 
S
o
m
e
(
T
u
b
e
I
d
(
0
)
)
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
 
&
m
u
t
 
c
e
l
l
s
[
1
.
.
4
]
 
{
 
 
 
 
 
 
 
 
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
 
=
 
t
r
u
e
;
 
 
 
 
 
 
 
 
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
 
=
 
t
r
u
e
;
 
 
 
 
}
 
 
 
 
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
_
w
i
t
h
_
t
u
b
e
s
(
 
 
 
 
 
 
 
 
5
,
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
c
e
l
l
s
,
 
 
 
 
 
 
 
 
v
e
c
!
[
T
u
b
e
F
a
c
t
:
:
e
x
p
l
i
c
i
t
(
(
0
,
 
0
)
,
 
(
4
,
 
0
)
,
 
2
,
 
v
e
c
!
[
2
,
 
2
,
 
2
,
 
2
]
)
]
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
p
a
t
h
 
=
 
f
i
n
d
_
p
a
t
h
_
o
v
e
r
(
&
g
r
i
d
,
 
&
t
e
r
r
a
i
n
,
 
(
0
,
 
0
)
,
 
(
4
,
 
0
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
e
x
p
l
i
c
i
t
 
n
o
n
z
e
r
o
 
t
u
b
e
 
s
h
o
u
l
d
 
b
r
i
d
g
e
 
b
l
o
c
k
e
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
 
c
e
l
l
s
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
p
a
t
h
,
 
v
e
c
!
[
(
0
,
 
0
)
,
 
(
4
,
 
0
)
]
)
;
}
/
/
/
 
A
 
r
e
f
u
s
e
d
 
t
u
n
n
e
l
 
e
x
i
t
 
t
h
a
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
 
e
n
d
s
 
t
h
e
 
p
a
t
h
 
a
t
 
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
/
/
/
 
j
u
s
t
 
a
s
 
a
 
r
e
f
u
s
e
d
 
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
 
d
o
e
s
 
(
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
,
 
0
x
0
0
4
2
A
1
7
D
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
 
a
_
r
e
f
u
s
e
d
_
t
u
n
n
e
l
_
e
x
i
t
_
e
n
d
s
_
t
h
e
_
r
o
u
t
e
_
a
t
_
i
t
s
_
e
n
t
r
a
n
c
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
_
>
 
=
 
(
0
.
.
6
)
.
m
a
p
(
|
x
|
 
m
a
k
e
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
x
,
 
0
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
 
 
 
 
l
e
t
 
(
e
n
t
r
a
n
c
e
,
 
e
x
i
t
)
 
=
 
(
(
1
,
 
0
)
,
 
(
5
,
 
0
)
)
;
 
 
 
 
c
e
l
l
s
[
1
]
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
 
=
 
S
o
m
e
(
T
u
b
e
I
d
(
0
)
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
_
w
i
t
h
_
t
u
b
e
s
(
 
 
 
 
 
 
 
 
6
,
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
c
e
l
l
s
,
 
 
 
 
 
 
 
 
v
e
c
!
[
T
u
b
e
F
a
c
t
:
:
e
x
p
l
i
c
i
t
(
e
n
t
r
a
n
c
e
,
 
e
x
i
t
,
 
2
,
 
v
e
c
!
[
2
;
 
4
]
)
]
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
e
n
t
r
y
 
=
 
R
e
f
u
s
e
d
G
o
a
l
 
{
 
 
 
 
 
 
 
 
g
o
a
l
:
 
e
x
i
t
,
 
 
 
 
 
 
 
 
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
:
 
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
 
o
p
t
i
o
n
s
 
=
 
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
:
 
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
&
e
n
t
r
y
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
p
a
t
h
 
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
&
g
r
i
d
,
 
(
0
,
 
0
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
,
 
e
x
i
t
,
 
&
o
p
t
i
o
n
s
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
 
 
 
 
 
 
 
 
p
a
t
h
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
,
 
 
 
 
 
 
 
 
[
(
0
,
 
0
)
,
 
e
n
t
r
a
n
c
e
]
 
 
 
 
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
a
t
c
h
e
s
!
(
 
 
 
 
 
 
 
 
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
&
g
r
i
d
,
 
e
n
t
r
a
n
c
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
G
r
o
u
n
d
,
 
e
x
i
t
,
 
&
o
p
t
i
o
n
s
)
,
 
 
 
 
 
 
 
 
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
 
a
s
t
a
r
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
s
t
e
p
_
a
u
t
o
_
s
h
e
l
l
_
t
u
b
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
 
m
u
t
 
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
_
>
 
=
 
(
0
.
.
5
)
.
m
a
p
(
|
x
|
 
m
a
k
e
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
x
,
 
0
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
 
 
 
 
c
e
l
l
s
[
0
]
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
T
u
n
n
e
l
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
 
 
 
 
c
e
l
l
s
[
0
]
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
 
=
 
S
o
m
e
(
T
u
b
e
I
d
(
0
)
)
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
 
&
m
u
t
 
c
e
l
l
s
[
1
.
.
4
]
 
{
 
 
 
 
 
 
 
 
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
 
=
 
t
r
u
e
;
 
 
 
 
 
 
 
 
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
 
=
 
t
r
u
e
;
 
 
 
 
}
 
 
 
 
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
_
w
i
t
h
_
t
u
b
e
s
(
 
 
 
 
 
 
 
 
5
,
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
c
e
l
l
s
,
 
 
 
 
 
 
 
 
v
e
c
!
[
T
u
b
e
F
a
c
t
:
:
a
u
t
o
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
(
(
0
,
 
0
)
,
 
2
)
]
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
p
a
t
h
 
=
 
f
i
n
d
_
p
a
t
h
_
o
v
e
r
(
&
g
r
i
d
,
 
&
t
e
r
r
a
i
n
,
 
(
0
,
 
0
)
,
 
(
4
,
 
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
!
(
 
 
 
 
 
 
 
 
p
a
t
h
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
,
 
 
 
 
 
 
 
 
"
z
e
r
o
-
s
t
e
p
 
a
u
t
o
 
s
h
e
l
l
 
m
u
s
t
 
n
o
t
 
c
r
e
a
t
e
 
a
 
v
i
s
i
b
l
e
 
t
u
b
e
 
r
o
u
t
e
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
 
a
s
t
a
r
_
w
a
l
k
s
_
s
t
o
c
k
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
c
e
l
l
s
_
w
i
t
h
o
u
t
_
e
x
p
l
i
c
i
t
_
t
u
b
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
_
>
 
=
 
(
0
.
.
5
)
.
m
a
p
(
|
x
|
 
m
a
k
e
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
x
,
 
0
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
 
 
 
 
l
e
t
 
m
u
t
 
t
u
b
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
 
 
 
 
f
o
r
 
c
e
l
l
 
i
n
 
&
m
u
t
 
c
e
l
l
s
[
1
.
.
4
]
 
{
 
 
 
 
 
 
 
 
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
T
u
n
n
e
l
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
 
=
 
S
o
m
e
(
T
u
b
e
I
d
(
t
u
b
e
s
.
l
e
n
(
)
 
a
s
 
u
1
6
)
)
;
 
 
 
 
 
 
 
 
t
u
b
e
s
.
p
u
s
h
(
T
u
b
e
F
a
c
t
:
:
a
u
t
o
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
(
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
 
2
)
)
;
 
 
 
 
}
 
 
 
 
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
_
w
i
t
h
_
t
u
b
e
s
(
5
,
 
1
,
 
c
e
l
l
s
,
 
t
u
b
e
s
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
f
a
c
t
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
a
l
l
(
|
t
u
b
e
|
 
t
u
b
e
.
s
o
u
r
c
e
 
 
 
 
 
 
 
 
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
S
o
u
r
c
e
:
:
A
u
t
o
L
o
w
B
r
i
d
g
e
 
 
 
 
 
 
 
 
&
&
 
t
u
b
e
.
p
a
t
h
_
l
e
n
(
)
 
=
=
 
0
)
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
p
a
t
h
 
=
 
f
i
n
d
_
p
a
t
h
_
o
v
e
r
(
&
g
r
i
d
,
 
&
t
e
r
r
a
i
n
,
 
(
0
,
 
0
)
,
 
(
4
,
 
0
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
s
t
o
c
k
 
a
u
t
o
 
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
 
c
e
l
l
s
 
s
h
o
u
l
d
 
r
e
m
a
i
n
 
n
o
r
m
a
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
 
c
e
l
l
s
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
p
a
t
h
,
 
v
e
c
!
[
(
0
,
 
0
)
,
 
(
1
,
 
0
)
,
 
(
2
,
 
0
)
,
 
(
3
,
 
0
)
,
 
(
4
,
 
0
)
]
)
;
}
/
/
 
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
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
-
m
o
v
i
n
g
 
b
l
o
c
k
e
r
)
 
c
o
s
t
s
.
 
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
 
i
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
/
/
 
r
u
l
e
 
o
f
 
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
.
 
T
h
e
 
l
i
v
e
 
c
h
a
i
n
 
a
n
d
 
t
h
e
/
/
 
o
r
i
g
i
n
a
l
 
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
'
s
 
c
o
n
t
r
o
l
s
 
a
r
e
 
t
e
s
t
e
d
 
i
n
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
f
o
o
t
_
p
a
t
h
:
:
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
t
e
s
t
s
`
.
/
/
 
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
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
:
 
o
n
l
y
 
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
 
t
h
e
 
c
h
a
i
n
;
 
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
/
/
/
 
a
r
o
u
n
d
 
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
 
j
a
m
s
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
d
e
2
_
u
r
g
e
n
c
y
_
s
e
l
e
c
t
s
_
t
h
e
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
_
a
n
d
_
o
n
l
y
_
z
e
r
o
_
a
s
k
s
_
t
h
e
_
c
h
a
i
n
(
)
 
{
 
 
 
 
f
o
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
 
j
a
m
s
,
 
e
x
p
e
c
t
e
d
)
 
i
n
 
[
 
 
 
 
 
 
 
 
(
0
,
 
f
a
l
s
e
,
 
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
)
,
 
 
 
 
 
 
 
 
(
0
,
 
t
r
u
e
,
 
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
)
,
 
 
 
 
 
 
 
 
(
1
,
 
f
a
l
s
e
,
 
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
)
,
 
 
 
 
 
 
 
 
(
2
,
 
t
r
u
e
,
 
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
)
,
 
 
 
 
 
 
 
 
(
3
,
 
f
a
l
s
e
,
 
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
)
,
 
 
 
 
]
 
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
l
t
i
p
l
i
e
r
 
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
 
 
 
 
 
 
 
 
 
 
 
 
a
s
k
e
d
 
=
 
t
r
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
O
k
:
:
<
_
,
 
(
)
>
(
j
a
m
s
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
,
 
O
k
(
e
x
p
e
c
t
e
d
)
,
 
"
u
r
g
e
n
c
y
 
{
u
r
g
e
n
c
y
}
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
a
s
k
e
d
,
 
u
r
g
e
n
c
y
 
=
=
 
0
,
 
"
u
r
g
e
n
c
y
 
{
u
r
g
e
n
c
y
}
"
)
;
 
 
 
 
}
}
/
/
 
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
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
 
0
x
4
0
0
0
0
 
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
 
t
e
s
t
s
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
 
t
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
 
c
o
n
s
u
m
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
8
3
0
.
/
/
 
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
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
o
v
e
r
l
a
y
_
u
s
e
s
_
x
o
r
_
p
a
r
i
t
y
(
)
 
{
 
 
 
 
l
e
t
 
m
u
t
 
o
v
e
r
l
a
y
 
=
 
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
!
(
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
e
m
p
t
y
(
)
)
;
 
 
 
 
o
v
e
r
l
a
y
.
t
o
g
g
l
e
(
(
3
,
 
1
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
(
3
,
 
1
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
e
m
p
t
y
(
)
)
;
 
 
 
 
o
v
e
r
l
a
y
.
t
o
g
g
l
e
(
(
3
,
 
1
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
(
3
,
 
1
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
e
m
p
t
y
(
)
)
;
 
 
 
 
/
/
 
C
e
l
l
s
 
t
o
g
g
l
e
d
 
i
n
 
n
o
 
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
 
o
r
d
e
r
 
s
t
a
y
 
m
a
r
k
e
d
 
u
n
t
i
l
 
t
o
g
g
l
e
d
 
a
g
a
i
n
,
 
 
 
 
/
/
 
a
n
d
 
n
o
 
o
t
h
e
r
 
c
e
l
l
 
i
s
,
 
i
n
s
i
d
e
 
t
h
e
i
r
 
r
a
n
g
e
 
o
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
.
 
 
 
 
f
o
r
 
c
e
l
l
 
i
n
 
[
(
5
,
 
2
)
,
 
(
1
,
 
9
)
,
 
(
5
,
 
0
)
,
 
(
3
0
0
,
 
4
)
,
 
(
1
,
 
8
)
,
 
(
5
,
 
0
)
]
 
{
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
.
t
o
g
g
l
e
(
c
e
l
l
)
;
 
 
 
 
}
 
 
 
 
f
o
r
 
c
e
l
l
 
i
n
 
[
(
5
,
 
2
)
,
 
(
1
,
 
9
)
,
 
(
3
0
0
,
 
4
)
,
 
(
1
,
 
8
)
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
c
e
l
l
)
,
 
"
{
c
e
l
l
:
?
}
"
)
;
 
 
 
 
}
 
 
 
 
f
o
r
 
c
e
l
l
 
i
n
 
[
(
5
,
 
0
)
,
 
(
5
,
 
1
)
,
 
(
1
,
 
7
)
,
 
(
0
,
 
9
)
,
 
(
3
0
0
,
 
5
)
,
 
(
3
0
1
,
 
0
)
,
 
(
0
,
 
0
)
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
c
e
l
l
)
,
 
"
{
c
e
l
l
:
?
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
 
a
s
t
a
r
_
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
_
p
e
n
a
l
i
z
e
s
_
n
o
r
m
a
l
_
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
s
(
)
 
{
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
n
e
w
(
7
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
 
o
v
e
r
l
a
y
 
=
 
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
:
:
n
e
w
(
)
;
 
 
 
 
o
v
e
r
l
a
y
.
t
o
g
g
l
e
(
(
3
,
 
1
)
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
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
(
0
,
 
1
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
,
 
 
 
 
 
 
 
 
(
6
,
 
1
)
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
 
S
o
m
e
(
&
o
v
e
r
l
a
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
&
g
r
i
d
)
)
 
 
 
 
 
 
 
 
}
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
m
a
r
k
e
d
 
n
o
r
m
a
l
-
e
d
g
e
 
r
o
u
t
e
 
s
h
o
u
l
d
 
s
t
i
l
l
 
h
a
v
e
 
a
 
d
e
t
o
u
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
!
(
 
 
 
 
 
 
 
 
!
p
a
t
h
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
s
t
e
p
|
 
(
s
t
e
p
.
r
x
,
 
s
t
e
p
.
r
y
)
 
=
=
 
(
3
,
 
1
)
)
,
 
 
 
 
 
 
 
 
"
A
*
 
s
h
o
u
l
d
 
a
v
o
i
d
 
t
h
e
 
m
a
r
k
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
 
c
e
l
l
 
w
h
e
n
 
a
 
c
o
m
p
a
r
a
b
l
e
 
u
n
m
a
r
k
e
d
 
r
o
u
t
e
 
e
x
i
s
t
s
:
 
{
:
?
}
"
,
 
 
 
 
 
 
 
 
p
a
t
h
 
 
 
 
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
 
a
s
t
a
r
_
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
a
p
p
l
y
_
t
o
_
d
i
r
e
c
t
i
o
n
8
_
t
u
b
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
 
m
u
t
 
c
e
l
l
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
 
 
 
 
f
o
r
 
y
 
i
n
 
0
.
.
3
 
{
 
 
 
 
 
 
 
 
f
o
r
 
x
 
i
n
 
0
.
.
5
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
e
l
l
s
.
p
u
s
h
(
m
a
k
e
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
x
,
 
y
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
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
 
5
;
 
/
/
 
(
0
,
 
1
)
 
 
 
 
c
e
l
l
s
[
s
t
a
r
t
_
i
d
x
]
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
T
u
n
n
e
l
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
 
 
 
 
c
e
l
l
s
[
s
t
a
r
t
_
i
d
x
]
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
 
=
 
S
o
m
e
(
T
u
b
e
I
d
(
0
)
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
_
w
i
t
h
_
t
u
b
e
s
(
 
 
 
 
 
 
 
 
5
,
 
 
 
 
 
 
 
 
3
,
 
 
 
 
 
 
 
 
c
e
l
l
s
,
 
 
 
 
 
 
 
 
v
e
c
!
[
T
u
b
e
F
a
c
t
:
:
e
x
p
l
i
c
i
t
(
(
0
,
 
1
)
,
 
(
4
,
 
1
)
,
 
2
,
 
v
e
c
!
[
2
,
 
2
]
)
]
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
m
u
t
 
o
v
e
r
l
a
y
 
=
 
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
:
:
n
e
w
(
)
;
 
 
 
 
o
v
e
r
l
a
y
.
t
o
g
g
l
e
(
(
4
,
 
1
)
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
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
(
0
,
 
1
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
,
 
 
 
 
 
 
 
 
(
4
,
 
1
)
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
:
 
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
 
S
o
m
e
(
&
o
v
e
r
l
a
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
&
g
r
i
d
)
)
 
 
 
 
 
 
 
 
}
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
e
x
p
l
i
c
i
t
 
t
u
b
e
 
e
d
g
e
 
s
h
o
u
l
d
 
r
e
m
a
i
n
 
u
s
a
b
l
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
 
e
x
i
t
 
i
s
 
m
a
r
k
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
_
e
q
!
(
 
 
 
 
 
 
 
 
p
a
t
h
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
s
t
e
p
|
 
(
s
t
e
p
.
r
x
,
 
s
t
e
p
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
,
 
 
 
 
 
 
 
 
v
e
c
!
[
(
0
,
 
1
)
,
 
(
4
,
 
1
)
]
,
 
 
 
 
 
 
 
 
"
d
i
r
e
c
t
i
o
n
-
8
 
t
u
b
e
 
e
d
g
e
 
s
h
o
u
l
d
 
b
y
p
a
s
s
 
n
o
r
m
a
l
 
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
 
a
s
t
a
r
_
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
o
v
e
r
l
a
y
_
i
s
_
s
e
a
r
c
h
_
s
c
o
p
e
d
_
a
n
d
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
m
u
t
a
t
e
_
p
a
t
h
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
 
g
r
i
d
 
=
 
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
n
e
w
(
7
,
 
3
)
;
 
 
 
 
l
e
t
 
b
e
f
o
r
e
 
=
 
g
r
i
d
.
c
l
o
n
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
 
o
v
e
r
l
a
y
 
=
 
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
:
:
n
e
w
(
)
;
 
 
 
 
o
v
e
r
l
a
y
.
t
o
g
g
l
e
(
(
3
,
 
1
)
)
;
 
 
 
 
l
e
t
 
_
 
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
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
(
0
,
 
1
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
,
 
 
 
 
 
 
 
 
(
6
,
 
1
)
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
 
S
o
m
e
(
&
o
v
e
r
l
a
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
&
g
r
i
d
)
)
 
 
 
 
 
 
 
 
}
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
 
s
h
o
u
l
d
 
s
t
i
l
l
 
f
i
n
d
 
a
 
p
a
t
h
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
g
r
i
d
.
c
e
l
l
s
,
 
b
e
f
o
r
e
.
c
e
l
l
s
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
,
 
b
e
f
o
r
e
.
w
i
d
t
h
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
,
 
b
e
f
o
r
e
.
h
e
i
g
h
t
)
;
}
f
n
 
r
o
w
_
l
e
v
e
l
0
_
g
r
a
p
h
(
z
o
n
e
s
:
 
&
[
Z
o
n
e
I
d
]
)
 
-
>
 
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
 
{
 
 
 
 
l
e
t
 
z
o
n
e
_
c
o
u
n
t
 
=
 
z
o
n
e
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
.
m
a
x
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
 
 
 
 
l
e
t
 
m
u
t
 
g
r
a
p
h
 
=
 
 
 
 
 
 
 
 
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
:
:
n
e
w
(
z
o
n
e
_
c
o
u
n
t
)
.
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
z
o
n
e
_
i
d
s
(
z
o
n
e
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
 
z
o
n
e
s
.
l
e
n
(
)
 
a
s
 
u
1
6
,
 
1
)
;
 
 
 
 
f
o
r
 
z
o
n
e
 
i
n
 
1
.
.
=
z
o
n
e
_
c
o
u
n
t
 
{
 
 
 
 
 
 
 
 
g
r
a
p
h
.
s
e
t
_
r
e
c
o
r
d
(
Z
o
n
e
R
e
c
o
r
d
:
:
n
e
w
(
z
o
n
e
,
 
0
,
 
0
)
)
;
 
 
 
 
}
 
 
 
 
g
r
a
p
h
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
 
a
s
t
a
r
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
_
r
e
j
e
c
t
s
_
u
n
m
a
r
k
e
d
_
o
n
e
_
r
i
n
g
_
z
o
n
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
l
o
c
k
e
r
_
e
x
c
e
p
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
 
g
r
i
d
 
=
 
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
n
e
w
(
3
,
 
1
)
;
 
 
 
 
l
e
t
 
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
 
=
 
r
o
w
_
l
e
v
e
l
0
_
g
r
a
p
h
(
&
[
1
,
 
2
,
 
3
]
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
_
z
o
n
e
s
 
=
 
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
:
:
f
r
o
m
_
i
t
e
r
(
[
1
,
 
3
]
)
;
 
 
 
 
l
e
t
 
b
l
o
c
k
e
r
_
c
o
u
n
t
s
 
=
 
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
:
:
n
e
w
(
3
,
 
1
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
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
(
0
,
 
0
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
,
 
 
 
 
 
 
 
 
(
2
,
 
0
)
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
 
S
o
m
e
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
a
r
k
e
d
_
z
o
n
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
b
l
o
c
k
e
r
_
c
o
u
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
[
]
,
 
 
 
 
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
&
g
r
i
d
)
)
 
 
 
 
 
 
 
 
}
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
 
 
 
 
 
 
 
 
p
a
t
h
.
i
s
_
e
r
r
(
)
,
 
 
 
 
 
 
 
 
"
u
n
m
a
r
k
e
d
 
z
o
n
e
 
2
 
s
h
o
u
l
d
 
b
e
 
r
e
j
e
c
t
e
d
 
w
h
e
n
 
i
t
 
h
a
s
 
n
o
 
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
 
e
x
c
e
p
t
i
o
n
"
 
 
 
 
)
;
}
/// The shared field's route is not bounded by the hierarchy's corridor. The
/// corridor is the native search's own filter over the cells it expands, and
/// the native abandons it when its precheck fails and runs the plain search
/// over the whole map; the corridor is one search's route from its own start,
/// so a field shared by the movers of a mass order cannot hold to all of
/// them. The walk's route is the plain search's kind of route, not the
/// corridor search's.
#[test]
fn the_shared_field_is_not_bounded_by_the_hierarchy_corridor() {
    let grid = PathGrid::new(3, 1);
    let level0_zones = row_level0_graph(&[1, 2, 3]);
    let marked_zones = MarkedZones::from_iter([1]);
    let blocker_counts = BlockerNeighborCounts::new(3, 1);
    // The field walks straight from (0,0) to (2,0), through the unmarked
    // zone 2 the corridor refuses.
    let field = GoalField::build(&grid, (2, 0)).expect("the field");

    // The corridor search alone refuses the unmarked zone.
    let corridor = astar_search(
        &grid,
        (0, 0),
        MovementLayer::Ground,
        (2, 0),
        &AStarOptions {
            hierarchy_gate: Some(HierarchyGate {
                level0_zones: &level0_zones,
                marked_level0: &marked_zones,
                blocker_neighbor_counts: &blocker_counts,
                level0_route: &[],
            }),
            ..AStarOptions::new(&WalkableEntry::new(&grid))
        },
    );
    assert!(
        corridor.is_err(),
        "the corridor search refuses the unmarked zone"
    );

    // The field's walk crosses it, and the search takes that route.
    let shared = astar_search(
        &grid,
        (0, 0),
        MovementLayer::Ground,
        (2, 0),
        &AStarOptions {
            hierarchy_gate: Some(HierarchyGate {
                level0_zones: &level0_zones,
                marked_level0: &marked_zones,
                blocker_neighbor_counts: &blocker_counts,
                level0_route: &[],
            }),
            field: Some(&field),
            ..AStarOptions::new(&WalkableEntry::new(&grid))
        },
    )
    .expect("the field's walk answers");
    assert_eq!(
        shared
            .iter()
            .map(|step| (step.rx, step.ry))
            .collect::<Vec<_>>(),
        vec![(0, 0), (1, 0), (2, 0)],
        "the shared field's route crosses the unmarked zone"
    );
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
 
a
s
t
a
r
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
_
a
l
l
o
w
s
_
o
f
f
_
m
a
r
k
e
r
_
c
e
l
l
_
w
i
t
h
_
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
(
)
 
{
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
n
e
w
(
3
,
 
1
)
;
 
 
 
 
l
e
t
 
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
 
=
 
r
o
w
_
l
e
v
e
l
0
_
g
r
a
p
h
(
&
[
1
,
 
2
,
 
3
]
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
_
z
o
n
e
s
 
=
 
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
:
:
f
r
o
m
_
i
t
e
r
(
[
1
,
 
3
]
)
;
 
 
 
 
l
e
t
 
m
u
t
 
b
l
o
c
k
e
r
_
c
o
u
n
t
s
 
=
 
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
:
:
n
e
w
(
3
,
 
1
)
;
 
 
 
 
b
l
o
c
k
e
r
_
c
o
u
n
t
s
.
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
1
,
 
0
,
 
1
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
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
(
0
,
 
0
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
,
 
 
 
 
 
 
 
 
(
2
,
 
0
)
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
 
S
o
m
e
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
a
r
k
e
d
_
z
o
n
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
b
l
o
c
k
e
r
_
c
o
u
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
[
]
,
 
 
 
 
 
 
 
 
 
 
 
 
}
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
&
g
r
i
d
)
)
 
 
 
 
 
 
 
 
}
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
 
e
x
c
e
p
t
i
o
n
 
s
h
o
u
l
d
 
p
e
r
m
i
t
 
t
h
e
 
o
n
e
 
u
n
m
a
r
k
e
d
 
m
i
d
d
l
e
 
z
o
n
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
_
e
q
!
(
 
 
 
 
 
 
 
 
p
a
t
h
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
s
t
e
p
|
 
(
s
t
e
p
.
r
x
,
 
s
t
e
p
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
,
 
 
 
 
 
 
 
 
v
e
c
!
[
(
0
,
 
0
)
,
 
(
1
,
 
0
)
,
 
(
2
,
 
0
)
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
 
a
s
t
a
r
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
_
m
a
r
k
e
r
_
f
o
l
l
o
w
s
_
t
h
e
_
m
a
r
k
e
d
_
s
t
r
a
i
g
h
t
_
p
a
t
h
(
)
 
{
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
n
e
w
(
4
,
 
1
)
;
 
 
 
 
l
e
t
 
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
 
=
 
r
o
w
_
l
e
v
e
l
0
_
g
r
a
p
h
(
&
[
1
,
 
2
,
 
3
,
 
4
]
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
_
z
o
n
e
s
 
=
 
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
:
:
f
r
o
m
_
i
t
e
r
(
[
1
,
 
2
,
 
3
,
 
4
]
)
;
 
 
 
 
l
e
t
 
b
l
o
c
k
e
r
_
c
o
u
n
t
s
 
=
 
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
:
:
n
e
w
(
4
,
 
1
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
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
(
0
,
 
0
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
,
 
 
 
 
 
 
 
 
(
3
,
 
0
)
,
 
 
 
 
 
 
 
 
S
o
m
e
(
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
m
a
r
k
e
d
_
z
o
n
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
b
l
o
c
k
e
r
_
c
o
u
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
[
]
,
 
 
 
 
 
 
 
 
 
 
 
 
}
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
 
(
0
,
 
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
)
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
&
g
r
i
d
)
,
            field: None,
 
 
 
 
 
 
 
 
}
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
m
a
r
k
e
d
 
s
t
r
a
i
g
h
t
 
p
a
t
h
 
s
h
o
u
l
d
 
s
u
c
c
e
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
_
e
q
!
(
 
 
 
 
 
 
 
 
p
a
t
h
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
t
e
p
|
 
(
s
t
e
p
.
r
x
,
 
s
t
e
p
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
,
 
 
 
 
 
 
 
 
v
e
c
!
[
(
0
,
 
0
)
,
 
(
1
,
 
0
)
,
 
(
2
,
 
0
)
,
 
(
3
,
 
0
)
]
 
 
 
 
)
;
}
/
/
 
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
/
/
 
W
a
t
e
r
 
/
 
n
a
v
a
l
 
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
 
t
e
s
t
s
/
/
 
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
-
#
[
t
e
s
t
]
f
n
 
t
e
s
t
_
c
l
i
f
f
_
c
e
l
l
s
_
r
e
m
a
i
n
_
p
a
t
h
g
r
i
d
_
b
l
o
c
k
e
d
(
)
 
{
 
 
 
 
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
,
 
 
 
 
 
 
 
 
1
,
 
 
 
 
 
 
 
 
v
e
c
!
[
 
 
 
 
 
 
 
 
 
 
 
 
m
a
k
e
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
0
,
 
0
)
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
C
e
l
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
.
m
a
k
e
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
1
,
 
0
)
 
 
 
 
 
 
 
 
 
 
 
 
}
,
 
 
 
 
 
 
 
 
 
 
 
 
m
a
k
e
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
2
,
 
0
)
,
 
 
 
 
 
 
 
 
]
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
g
r
i
d
:
 
P
a
t
h
G
r
i
d
 
=
 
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
 
 
 
 
a
s
s
e
r
t
!
(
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
0
,
 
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
!
(
!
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
1
,
 
0
)
,
 
"
C
l
i
f
f
 
c
e
l
l
 
m
u
s
t
 
r
e
m
a
i
n
 
b
l
o
c
k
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
2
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
r
e
s
o
l
v
e
d
_
z
e
r
o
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
p
a
t
h
_
i
n
p
u
t
(
)
 
{
 
 
 
 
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
:
 
S
o
m
e
(
0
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
b
l
o
c
k
s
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
a
k
e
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
 
g
r
i
d
 
=
 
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
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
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
0
,
 
0
)
,
 
 
 
 
 
 
 
 
"
r
e
s
o
l
v
e
d
 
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
0
 
i
s
 
a
 
w
a
l
k
a
b
l
e
 
P
a
t
h
G
r
i
d
 
i
n
p
u
t
"
 
 
 
 
)
;
}
/
/
/
 
A
 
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
`
 
s
h
o
r
t
 
o
f
 
t
h
e
 
f
u
l
l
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
 
b
l
o
c
k
s
 
v
e
h
i
c
l
e
s
 
b
u
t
 
n
o
t
 
i
n
f
a
n
t
r
y
.
 
5
6
 
o
f
 
6
0
 
s
t
o
c
k
 
t
e
m
p
e
r
a
t
e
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
y
p
e
s
 
a
r
e
 
`
=
4
`
,
 
i
.
e
.
 
a
 
s
i
n
g
l
e
 
s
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
.
f
n
 
t
r
e
e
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
,
 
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
:
 
S
o
m
e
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
b
i
t
s
)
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
b
l
o
c
k
s
:
 
b
i
t
s
 
!
=
 
0
,
 
 
 
 
 
 
 
 
/
/
 
R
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
l
d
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
 
o
b
j
e
c
t
 
i
n
t
o
 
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
;
 
 
 
 
 
 
 
 
/
/
 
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
 
i
s
 
t
h
e
 
v
a
l
u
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
:
 
b
i
t
s
 
!
=
 
0
,
 
 
 
 
 
 
 
 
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
a
k
e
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
r
x
,
 
r
y
)
 
 
 
 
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
 
p
a
r
t
i
a
l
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
_
b
l
o
c
k
s
_
v
e
h
i
c
l
e
s
_
b
u
t
_
n
o
t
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
)
 
{
 
 
 
 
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
2
,
 
1
,
 
v
e
c
!
[
t
r
e
e
_
c
e
l
l
(
0
,
 
0
,
 
4
)
,
 
m
a
k
e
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
1
,
 
0
)
]
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
 
 
 
a
s
s
e
r
t
!
(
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
0
,
 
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
!
(
!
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
0
,
 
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
g
r
i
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
0
,
 
0
)
,
 
0
x
1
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
 
f
u
l
l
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
_
t
o
o
(
)
 
{
 
 
 
 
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
t
r
e
e
_
c
e
l
l
(
0
,
 
0
,
 
7
)
]
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
 
 
 
a
s
s
e
r
t
!
(
!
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
0
,
 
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
!
(
!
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
0
,
 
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
g
r
i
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
0
,
 
0
)
,
 
0
x
1
C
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
_
f
i
v
e
_
a
n
d
_
s
i
x
_
l
e
a
v
e
_
o
n
e
_
s
u
b
c
e
l
l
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
)
 
{
 
 
 
 
f
o
r
 
b
i
t
s
 
i
n
 
[
5
u
8
,
 
6
u
8
]
 
{
 
 
 
 
 
 
 
 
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
t
r
e
e
_
c
e
l
l
(
0
,
 
0
,
 
b
i
t
s
)
]
)
;
 
 
 
 
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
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
0
,
 
0
)
,
 
"
b
i
t
s
=
{
b
i
t
s
}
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
!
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
0
,
 
0
)
,
 
"
b
i
t
s
=
{
b
i
t
s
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
 
t
e
r
r
a
i
n
_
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
_
n
e
v
e
r
_
r
e
o
p
e
n
s
_
a
_
c
l
i
f
f
_
c
e
l
l
(
)
 
{
 
 
 
 
l
e
t
 
c
l
i
f
f
_
w
i
t
h
_
t
r
e
e
 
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
 
{
 
 
 
 
 
 
 
 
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
,
 
 
 
 
 
 
 
 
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
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
.
.
t
r
e
e
_
c
e
l
l
(
0
,
 
0
,
 
4
)
 
 
 
 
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
c
l
i
f
f
_
w
i
t
h
_
t
r
e
e
]
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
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
 
 
 
 
a
s
s
e
r
t
!
(
!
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
0
,
 
0
)
)
;
}
/// The heuristic's root is the x87-stored root, bit for bit, over the
/// offsets a cell can hold: the small ones, the ones past the binary32
/// chopping boundary, and the 32-bit wrap of a far corner.
#[test]
fn the_heuristic_root_matches_the_x87_stored_root() {
    use crate::util::native_x87::{X87Chop53, sqrt_approx_f32};

    for (dx, dy) in [
        (0i32, 0i32),
        (1, 0),
        (0, 1),
        (3, 4),
        (255, 255),
        (4096, 4096),
        (32767, 32767),
        (-32768, -32768),
    ] {
        let cell = (dx as u16, dy as u16);
        let goal = (0u16, 0u16);
        let squares = dy.wrapping_mul(dy).wrapping_add(dx.wrapping_mul(dx));
        let expected = sqrt_approx_f32(X87Chop53::load_i32(squares))
            .expect("a square is finite")
            .bits();
        assert_eq!(
            heuristic(cell, goal).to_bits(),
            expected,
            "offset {dx},{dy}"
        );
    }
}

/// A shared goal field's gradient: the walk asks one cell per step, where
/// the search asks every neighbour of every cell it expands, and it reaches
/// the goal.
#[test]
fn the_gradient_walk_asks_one_cell_per_step() {
    let grid = PathGrid::new(9, 9);
    let field = GoalField::build(&grid, (8, 0)).expect("the goal is on the grid");
    let entry = AskLog {
        walls: Vec::new(),
        asks: RefCell::new(Vec::new()),
    };
    let path = astar_search(
        &grid,
        (0, 0),
        MovementLayer::Ground,
        (8, 0),
        &AStarOptions {
            field: Some(&field),
            ..AStarOptions::new(&entry)
        },
    )
    .expect("the route down the gradient");
    assert_eq!(path.last().map(|step| (step.rx, step.ry)), Some((8, 0)));
    let walk_asks = entry.asks.borrow().len();
    assert_eq!(walk_asks, path.len() - 1, "one ask per step of the walk");

    // The control: the stock search asks every neighbour of every cell it
    // expands.
    let stock = AskLog {
        walls: Vec::new(),
        asks: RefCell::new(Vec::new()),
    };
    astar_search(
        &grid,
        (0, 0),
        MovementLayer::Ground,
        (8, 0),
        &AStarOptions::new(&stock),
    )
    .expect("the route");
    assert!(
        stock.asks.borrow().len() > walk_asks,
        "the search asks more cells than the walk"
    );
}

/// A cell the mover may not enter sends the walk back to the stock search,
/// which routes round it. The field's plane is the ground one, which does
/// not know the mover's own rules.
#[test]
fn a_refused_cell_on_the_gradient_sends_the_search_back_to_the_stock_one() {
    let grid = PathGrid::new(9, 9);
    let field = GoalField::build(&grid, (8, 0)).expect("the goal is on the grid");
    let route = field
        .route_cells_from((0, 0))
        .expect("the start reaches the goal");
    // A cell of the field's own route, which this mover may not enter.
    let refused = route[route.len() / 2];
    let entry = AskLog {
        walls: vec![refused],
        asks: RefCell::new(Vec::new()),
    };
    let path = astar_search(
        &grid,
        (0, 0),
        MovementLayer::Ground,
        (8, 0),
        &AStarOptions {
            field: Some(&field),
            ..AStarOptions::new(&entry)
        },
    )
    .expect("the stock search routes round the refused cell");
    assert_eq!(path.last().map(|step| (step.rx, step.ry)), Some((8, 0)));
    assert!(
        !path.iter().any(|step| (step.rx, step.ry) == refused),
        "the route goes round the refused cell"
    );
}
