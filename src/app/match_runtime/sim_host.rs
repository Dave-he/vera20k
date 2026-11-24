/
/
!
 
T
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
 
o
w
n
e
r
 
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
,
 
p
h
a
s
e
 
1
)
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
t
 
i
s
/
/
!
 
m
e
a
n
t
 
t
o
 
b
e
c
o
m
e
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
c
e
n
a
r
i
o
'
s
 
[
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
]
,
 
i
f
/
/
!
 
a
n
y
,
 
a
n
d
 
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
 
s
t
a
t
e
 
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
 
w
o
r
l
d
.
/
/
!
/
/
!
 
P
h
a
s
e
 
3
 
l
e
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
o
r
 
o
n
e
 
j
o
b
/
/
!
 
(
[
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
]
)
,
 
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
s
 
i
t
 
g
o
e
s
:
 
a
 
c
o
p
y
/
/
!
 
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
 
a
s
 
t
h
e
 
j
o
b
 
f
o
u
n
d
 
i
t
.
 
W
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
 
i
s
 
a
w
a
y
,
 
r
e
a
d
s
 
s
e
e
/
/
!
 
t
h
a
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
 
a
n
y
 
w
r
i
t
e
 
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
/
/
!
 
j
o
b
 
t
o
 
e
n
d
;
 
t
h
e
 
j
o
b
'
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
 
f
o
r
/
/
!
 
[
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
`
]
.
 
B
a
c
k
 
h
o
m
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
 
i
s
 
d
r
o
p
p
e
d
 
a
n
d
 
r
e
a
d
s
/
/
!
 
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
.
 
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
 
e
i
t
h
e
r
 
w
a
y
,
 
c
a
p
t
u
r
e
d
/
/
!
 
f
r
o
m
 
a
 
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
 
t
h
e
 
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
;
 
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
s
 
c
o
p
y
/
/
!
 
t
h
e
 
w
o
r
l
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
m
 
o
n
l
y
 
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
.
/
/
!
/
/
!
 
A
 
f
r
a
m
e
-
l
o
o
p
 
p
a
s
s
 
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
 
f
o
r
 
a
 
l
e
n
t
 
j
o
b
:
 
t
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
 
i
t
 
o
n
l
y
/
/
!
 
o
n
c
e
 
i
t
 
h
a
s
 
e
n
d
e
d
 
(
[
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
]
)
,
 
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
 
t
h
r
e
a
d
/
/
!
 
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
 
w
h
e
n
 
i
t
 
e
n
d
s
 
(
[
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
]
)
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
'
s
/
/
!
 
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
 
n
e
v
e
r
 
w
a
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
/
/
!
 
W
o
r
k
e
r
 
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
.
/
/
!
/
/
!
 
R
e
a
d
s
 
t
a
k
e
 
[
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
r
u
n
t
i
m
e
`
]
.
 
A
 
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
 
w
i
t
h
/
/
!
 
[
`
S
i
m
W
r
i
t
e
`
]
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
c
e
 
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
/
/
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
 
i
s
 
e
x
p
l
i
c
i
t
 
a
n
d
 
f
o
u
n
d
 
b
y
 
o
n
e
 
s
e
a
r
c
h
.
 
T
h
e
 
l
a
t
e
r
 
p
h
a
s
e
s
 
t
u
r
n
/
/
!
 
e
a
c
h
 
r
o
u
t
e
 
i
n
t
o
 
i
t
s
 
o
w
n
 
o
p
e
r
a
t
i
o
n
:
 
c
o
m
m
a
n
d
s
 
b
e
c
o
m
e
 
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
,
 
t
h
e
 
t
i
c
k
/
/
!
 
m
o
v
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
,
 
a
n
d
 
t
h
e
 
f
e
w
 
r
o
u
t
e
s
 
t
h
a
t
 
m
u
s
t
 
s
t
a
y
/
/
!
 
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
 
a
r
e
 
t
h
e
 
o
n
e
s
 
s
t
i
l
l
 
n
a
m
e
d
 
h
e
r
e
.
u
s
e
 
s
t
d
:
:
a
n
y
:
:
A
n
y
;
u
s
e
 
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
{
A
r
c
,
 
C
o
n
d
v
a
r
,
 
P
o
i
s
o
n
E
r
r
o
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
T
y
p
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
{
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
C
h
e
c
k
s
u
m
H
i
s
t
o
r
y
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
:
:
M
u
t
e
x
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
t
i
m
e
:
:
{
D
u
r
a
t
i
o
n
,
 
I
n
s
t
a
n
t
}
;
/
/
/
 
W
h
a
t
 
a
 
l
e
n
t
 
j
o
b
 
r
e
t
u
r
n
s
,
 
f
o
r
 
i
t
s
 
o
w
n
e
r
 
t
o
 
d
o
w
n
c
a
s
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
 
t
y
p
e
 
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
 
=
 
B
o
x
<
d
y
n
 
A
n
y
 
+
 
S
e
n
d
>
;
/
/
/
 
W
o
r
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
u
n
s
 
o
n
 
t
h
e
 
l
e
n
t
 
r
u
n
t
i
m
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
 
t
y
p
e
 
S
i
m
J
o
b
 
=
 
B
o
x
<
d
y
n
 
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
)
 
-
>
 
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
 
+
 
S
e
n
d
>
;
t
y
p
e
 
R
e
t
u
r
n
e
d
 
=
 
(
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
J
o
b
R
e
s
u
l
t
>
)
;
/
/
/
 
W
a
k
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
 
l
o
o
p
 
o
n
c
e
 
a
 
l
e
n
t
 
j
o
b
 
h
a
s
 
e
n
d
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
 
t
y
p
e
 
S
i
m
W
a
k
e
 
=
 
A
r
c
<
d
y
n
 
F
n
(
)
 
+
 
S
e
n
d
 
+
 
S
y
n
c
>
;
/
/
/
 
W
h
y
 
a
 
c
a
l
l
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
.
 
E
a
c
h
 
r
o
u
t
e
 
i
s
 
a
 
f
a
m
i
l
y
 
o
f
 
w
r
i
t
e
s
 
t
h
a
t
/
/
/
 
a
 
l
a
t
e
r
 
p
h
a
s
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
 
w
h
e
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
 
r
u
n
s
 
e
l
s
e
w
h
e
r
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
 
D
e
b
u
g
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
 
S
i
m
W
r
i
t
e
 
{
 
 
 
 
/
/
/
 
L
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
n
p
u
t
:
 
c
o
m
m
a
n
d
s
,
 
p
l
a
n
n
i
n
g
 
n
o
d
e
s
,
 
o
p
t
i
o
n
s
 
r
e
q
u
e
s
t
s
,
 
a
n
d
 
 
 
 
/
/
/
 
t
h
e
 
v
o
i
c
e
 
a
n
d
 
f
l
a
s
h
 
e
f
f
e
c
t
s
 
a
n
 
o
r
d
e
r
 
o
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
 
h
a
s
 
a
t
 
i
n
p
u
t
 
t
i
m
e
.
 
 
 
 
C
o
m
m
a
n
d
,
 
 
 
 
/
/
/
 
D
e
b
u
g
 
t
o
o
l
s
,
 
c
h
e
a
t
s
 
a
n
d
 
t
h
e
 
t
r
a
i
n
e
r
.
 
 
 
 
D
e
b
u
g
,
 
 
 
 
/
/
/
 
I
n
s
t
a
l
l
i
n
g
,
 
r
e
p
l
a
c
i
n
g
,
 
r
e
s
t
o
r
i
n
g
 
a
n
d
 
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
 
s
c
e
n
a
r
i
o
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
 
l
o
o
p
'
s
 
t
i
c
k
,
 
i
t
s
 
w
a
i
t
s
 
a
n
d
 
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
e
r
v
i
c
e
.
 
 
 
 
T
i
c
k
,
 
 
 
 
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
 
s
e
s
s
i
o
n
 
b
o
o
k
k
e
e
p
i
n
g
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
 
a
n
d
 
t
h
e
 
E
v
e
n
t
C
l
a
s
s
 
q
u
e
u
e
s
.
 
 
 
 
N
e
t
w
o
r
k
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
 
h
a
n
d
o
f
f
 
s
t
a
t
e
 
t
h
a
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
 
s
a
v
e
d
 
n
o
r
 
h
a
s
h
e
d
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
,
 
 
 
 
/
/
/
 
T
h
e
 
r
u
n
t
i
m
e
'
s
 
b
o
u
n
d
 
r
u
l
e
s
,
 
n
o
t
 
t
h
e
 
w
o
r
l
d
.
 
 
 
 
R
u
l
e
s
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
t
a
l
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
,
 
i
f
 
a
n
y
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
t
e
 
a
 
t
i
c
k
 
n
e
e
d
s
 
b
e
y
o
n
d
 
i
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
 
S
i
m
H
o
s
t
 
{
 
 
 
 
/
/
/
 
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
 
u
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
 
o
r
 
l
e
n
t
.
 
 
 
 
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
 
r
u
n
t
i
m
e
 
i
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
.
 
 
 
 
l
e
n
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
 
l
a
s
t
 
j
o
b
'
s
 
r
e
s
u
l
t
,
 
o
n
c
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
 
i
s
 
b
a
c
k
.
 
 
 
 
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
:
 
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
J
o
b
R
e
s
u
l
t
>
,
 
 
 
 
/
/
/
 
J
o
b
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
o
s
e
 
a
 
w
r
i
t
e
 
t
o
o
k
 
b
a
c
k
 
b
e
f
o
r
e
 
 
 
 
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
`
]
 
a
s
k
e
d
 
f
o
r
 
t
h
e
m
,
 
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
 
r
e
p
o
r
t
.
 
 
 
 
l
e
n
t
_
j
o
b
s
:
 
u
3
2
,
 
 
 
 
e
a
r
l
y
_
r
e
t
u
r
n
s
:
 
u
3
2
,
 
 
 
 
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
 
t
h
r
e
a
d
,
 
s
t
a
r
t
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
l
e
n
d
`
]
 
(
i
n
 
t
h
e
 
 
 
 
/
/
/
 
b
r
o
w
s
e
r
,
 
b
y
 
t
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
:
 
[
`
S
e
l
f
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
]
)
.
 
 
 
 
w
o
r
k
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
S
i
m
W
o
r
k
e
r
>
,
 
 
 
 
/
/
/
 
A
 
l
e
n
t
 
j
o
b
'
s
 
r
e
t
u
r
n
,
 
o
n
c
e
 
[
`
S
e
l
f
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
]
 
f
o
u
n
d
 
i
t
 
e
n
d
e
d
.
 
 
 
 
e
n
d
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
R
e
t
u
r
n
e
d
>
,
 
 
 
 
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
 
f
o
u
n
d
 
i
t
 
 
 
 
/
/
/
 
(
[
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
]
)
,
 
w
h
i
c
h
 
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
/
 
f
r
a
m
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
 
w
h
i
l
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
 
t
i
c
k
s
 
e
l
s
e
w
h
e
r
e
.
 
I
t
 
s
h
a
r
e
s
 
o
n
l
y
 
 
 
 
/
/
/
 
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
;
 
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
 
g
r
i
d
s
 
 
 
 
/
/
/
 
a
n
d
 
i
n
t
e
r
n
e
r
 
a
r
e
 
s
y
n
c
e
d
 
f
r
o
m
 
i
t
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
 
k
e
e
p
 
i
t
 
o
n
l
y
 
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
 
r
u
n
t
i
m
e
 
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
 
t
a
k
e
 
o
n
e
 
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
 
 
 
 
/
/
/
 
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
e
 
f
r
a
m
e
 
a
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
 
d
r
a
w
 
d
o
e
s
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
:
 
O
p
t
i
o
n
<
B
o
x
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
>
,
 
 
 
 
/
/
/
 
T
h
e
 
l
a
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
'
s
 
w
o
r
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
 
n
e
x
t
 
c
o
p
y
 
b
r
i
n
g
s
 
u
p
 
t
o
 
d
a
t
e
 
 
 
 
/
/
/
 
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
 
t
h
e
 
w
o
r
l
d
 
w
h
o
l
e
.
 
 
 
 
s
p
a
r
e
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
>
,
 
 
 
 
/
/
/
 
T
i
m
e
 
s
p
e
n
t
 
c
a
p
t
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
s
 
a
n
d
 
b
r
i
n
g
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
 
u
p
 
t
o
 
d
a
t
e
,
 
 
 
 
/
/
/
 
a
n
d
 
h
o
w
 
m
a
n
y
 
o
f
 
e
a
c
h
,
 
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
 
r
e
p
o
r
t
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
 
c
o
u
n
t
e
r
 
i
n
 
a
 
 
 
 
/
/
/
 
`
C
e
l
l
`
:
 
t
h
e
 
d
r
a
w
s
 
t
h
a
t
 
c
a
p
t
u
r
e
 
f
r
a
m
e
s
 
h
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
 
t
h
r
o
u
g
h
 
`
&
`
.
 
 
 
 
s
n
a
p
s
h
o
t
_
c
o
s
t
s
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
S
n
a
p
s
h
o
t
C
o
s
t
s
>
,
 
 
 
 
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
 
l
a
s
t
 
l
e
n
t
 
j
o
b
 
c
o
s
t
 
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
:
 
c
o
p
y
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
 
w
h
e
n
 
t
h
e
 
 
 
 
/
/
/
 
j
o
b
 
l
e
f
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
l
e
n
d
`
]
)
,
 
k
e
p
t
 
i
n
 
`
c
o
p
y
_
c
o
s
t
`
 
m
e
a
n
w
h
i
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
/
 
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
 
j
o
b
 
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
 
w
h
e
n
 
i
t
 
c
a
m
e
 
b
a
c
k
.
 
`
N
o
n
e
`
 
 
 
 
/
/
/
 
u
n
t
i
l
 
o
n
e
 
h
a
s
 
c
o
m
e
 
b
a
c
k
 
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
:
 
O
p
t
i
o
n
<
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
 
 
 
 
c
o
p
y
_
c
o
s
t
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
 
C
a
l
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
 
a
 
j
o
b
 
e
n
d
s
,
 
s
o
 
t
h
e
 
f
r
a
m
e
 
l
o
o
p
 
 
 
 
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
s
 
i
t
 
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
 
i
t
s
 
n
e
x
t
 
r
e
d
r
a
w
.
 
 
 
 
w
a
k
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
i
m
W
a
k
e
>
,
 
 
 
 
/
/
/
 
W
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
 
r
e
a
d
s
 
(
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
f
r
a
m
e
`
)
:
 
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
o
m
 
t
h
e
 
h
o
m
e
 
 
 
 
/
/
/
 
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
 
a
t
 
[
`
S
e
l
f
:
:
l
e
n
d
`
]
 
f
o
r
 
t
h
e
 
 
 
 
/
/
/
 
w
o
r
l
d
 
t
h
e
 
l
e
n
t
 
t
i
c
k
 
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
 
e
m
p
t
i
e
s
 
i
t
.
 
 
 
 
f
r
a
m
e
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
O
n
c
e
C
e
l
l
<
B
o
x
<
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
>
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
b
a
r
 
h
a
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
'
s
 
 
 
 
/
/
/
 
f
r
a
m
e
s
 
(
[
`
S
e
l
f
:
:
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
`
]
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
 
f
r
a
m
e
 
a
n
s
w
e
r
s
.
 
 
 
 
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
:
 
S
i
d
e
b
a
r
T
y
p
e
s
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
 
f
r
a
m
e
s
 
c
a
p
t
u
r
e
 
V
E
R
A
'
s
 
C
o
n
v
e
n
i
e
n
c
e
 
H
e
l
p
 
s
t
a
t
u
s
 
r
o
w
s
 
 
 
 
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
h
o
w
_
s
t
a
t
u
s
_
r
o
w
s
`
]
)
;
 
o
f
f
,
 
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
 
s
k
i
p
s
 
t
h
e
m
.
 
 
 
 
s
t
a
t
u
s
_
r
o
w
s
:
 
b
o
o
l
,
    /// The camera and the pass-by window around it, published each pass:
    /// the view the next capture answers for.
    view: Option<([f32; 2], crate::app::presentation::instances::PassByWindow)>,
 
 
 
 
/
/
/
 
G
l
o
b
a
l
 
B
0
4
4
7
4
 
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
 
t
i
m
e
r
 
(
`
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
)
:
 
 
 
 
/
/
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
 
t
h
a
t
 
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
 
r
e
t
a
i
n
,
 
w
r
i
t
t
e
n
 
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
d
 
o
n
l
y
 
 
 
 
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
i
c
k
.
 
 
 
 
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
,
}
i
m
p
l
 
S
i
m
H
o
s
t
 
{
 
 
 
 
/
/
/
 
T
h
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
c
e
n
a
r
i
o
'
s
 
r
u
n
t
i
m
e
,
 
f
o
r
 
r
e
a
d
i
n
g
:
 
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
 
 
 
 
/
/
/
 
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
 
i
s
 
l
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
 
r
u
n
t
i
m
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
>
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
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
 
s
e
l
f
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
s
_
d
e
r
e
f
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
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
s
_
r
e
f
(
)
 
 
 
 
}
 
 
 
 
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
 
r
u
n
t
i
m
e
 
w
h
i
l
e
 
i
t
 
i
s
 
h
o
m
e
;
 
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
 
a
 
t
i
c
k
 
h
a
s
 
i
t
.
 
F
o
r
 
 
 
 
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
s
 
t
h
a
t
 
r
e
a
d
 
w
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
 
m
a
y
 
n
o
t
 
(
o
b
j
e
c
t
s
'
 
p
a
t
h
s
,
 
t
h
e
 
p
a
t
h
 
 
 
 
/
/
/
 
g
r
i
d
)
:
 
t
h
e
y
 
s
h
o
w
 
n
o
t
h
i
n
g
 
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
 
{
 
 
 
 
 
 
 
 
s
e
l
f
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
s
_
r
e
f
(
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
l
e
n
t
 
|
|
 
s
e
l
f
.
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
s
o
m
e
(
)
 
 
 
 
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
 
r
u
n
t
i
m
e
 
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
 
i
s
_
l
e
n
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
l
e
n
t
 
 
 
 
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
s
 
m
a
y
 
t
i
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
 
 
 
 
/
/
/
 
(
[
`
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
]
)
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
e
d
 
b
r
o
w
s
e
r
 
b
u
i
l
d
 
l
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
 
 
 
 
/
/
/
 
u
n
t
i
l
 
i
t
s
 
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
;
 
t
h
e
 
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
 
b
u
i
l
d
s
 
h
a
v
e
 
n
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
]
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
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
(
)
 
&
&
 
s
e
l
f
.
w
o
r
k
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
w
o
r
k
e
r
|
 
w
o
r
k
e
r
.
r
u
n
n
i
n
g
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
-
t
h
r
e
a
d
s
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
(
)
 
 
 
 
}
 
 
 
 
/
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
 
o
f
 
a
 
f
r
a
m
e
-
l
o
o
p
 
p
a
s
s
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
 
m
a
y
 
g
o
 
o
n
.
 
A
 
p
a
s
s
 
g
o
e
s
 
o
n
 
 
 
 
/
/
/
 
o
n
l
y
 
o
n
c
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
 
e
n
d
e
d
;
 
u
n
t
i
l
 
t
h
e
n
 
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
 
 
 
 
/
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
 
p
a
s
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
 
e
n
d
 
w
a
k
e
s
 
 
 
 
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
w
a
k
e
`
]
)
 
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
.
 
W
i
t
h
 
`
w
a
i
t
`
,
 
a
 
d
e
s
k
t
o
p
 
p
a
s
s
 
g
o
e
s
 
o
n
 
 
 
 
/
/
/
 
a
n
y
w
a
y
 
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
 
t
h
e
 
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
t
i
c
k
:
:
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
)
,
 
f
o
r
 
 
 
 
/
/
/
 
r
u
n
s
 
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
s
 
m
u
s
t
 
e
a
c
h
 
f
o
l
l
o
w
 
a
 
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
'
s
 
 
 
 
/
/
/
 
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
 
i
f
 
i
t
 
w
a
i
t
s
 
o
n
 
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
h
e
r
e
 
`
w
a
i
t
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
;
 
t
h
e
r
e
 
t
h
i
s
 
a
l
s
o
 
s
t
a
r
t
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
 
w
o
r
k
e
r
 
f
o
r
 
t
h
e
 
 
 
 
/
/
/
 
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
 
t
h
a
t
 
c
a
n
 
u
s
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
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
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
]
 
 
 
 
 
 
 
 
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
w
o
r
k
e
r
)
 
=
 
&
m
u
t
 
s
e
l
f
.
w
o
r
k
e
r
 
{
            worker.running |= worker.ready.load(std::sync::atomic::Ordering::Acquire);
        } else if self.is_installed()
            && sim_thread_available()
            && crate::web::sim_worker::available()
        {
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
w
o
r
k
e
r
 
=
 
S
o
m
e
(
S
i
m
W
o
r
k
e
r
:
:
s
p
a
w
n
(
)
)
;
 
 
 
 
 
 
 
 
}
        self.job_ended() || (wait && !BROWSER_THREADS)
 
 
 
 
}
 
 
 
 
/
/
/
 
H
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
 
t
h
r
e
a
d
 
c
a
l
l
 
`
w
a
k
e
`
 
w
h
e
n
e
v
e
r
 
a
 
l
e
n
t
 
j
o
b
 
e
n
d
s
.
 
 
 
 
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
w
a
k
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
 
w
a
k
e
:
 
S
i
m
W
a
k
e
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
a
k
e
 
=
 
S
o
m
e
(
w
a
k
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
 
h
a
s
_
w
a
k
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
w
a
k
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
 
n
o
 
l
e
n
t
 
j
o
b
 
i
s
 
s
t
i
l
l
 
r
u
n
n
i
n
g
,
 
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
 
o
n
e
.
 
A
n
 
 
 
 
/
/
/
 
e
n
d
e
d
 
j
o
b
'
s
 
r
u
n
t
i
m
e
 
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
,
 
s
t
i
l
l
 
l
e
n
t
:
 
r
e
a
d
s
 
k
e
e
p
 
s
e
e
i
n
g
 
 
 
 
/
/
/
 
t
h
e
 
j
o
b
'
s
 
f
r
a
m
e
 
u
n
t
i
l
 
a
 
w
r
i
t
e
 
o
r
 
[
`
S
e
l
f
:
:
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
`
]
 
t
a
k
e
s
 
i
t
 
 
 
 
/
/
/
 
b
a
c
k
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
 
n
e
e
d
 
n
o
t
 
w
a
i
t
.
 
 
 
 
f
n
 
j
o
b
_
e
n
d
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
 
!
s
e
l
f
.
l
e
n
t
 
|
|
 
s
e
l
f
.
e
n
d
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
 
 
 
 
 
 
 
 
l
e
t
 
w
o
r
k
e
r
 
=
 
s
e
l
f
.
w
o
r
k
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
e
x
p
e
c
t
(
"
a
 
l
e
n
t
 
r
u
n
t
i
m
e
 
h
a
s
 
a
 
w
o
r
k
e
r
"
)
;
        self.ended = worker.returned.take();
        // A worker's panic aborts it, so its tick never comes back.
        #[cfg(all(
            feature = "wasm-threads",
            target_arch = "wasm32",
            target_os = "unknown"
        ))]
        if self.ended.is_none() {
            crate::web::sim_worker::raise_worker_panic();
        }
 
 
 
 
 
 
 
 
s
e
l
f
.
e
n
d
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
 
 
 
 
}
 
 
 
 
/
/
/
 
R
u
n
 
`
j
o
b
`
 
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
 
w
i
t
h
 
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
,
 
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
 
t
h
e
 
 
 
 
/
/
/
 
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
.
 
R
e
a
d
s
 
s
e
r
v
e
 
t
h
a
t
 
f
r
a
m
e
 
u
n
t
i
l
 
a
 
w
r
i
t
e
 
t
a
k
e
s
 
t
h
e
 
 
 
 
/
/
/
 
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
.
 
R
e
t
u
r
n
s
 
f
a
l
s
e
,
 
r
u
n
n
i
n
g
 
n
o
t
h
i
n
g
,
 
w
h
e
n
 
n
o
 
r
u
n
t
i
m
e
 
i
s
 
 
 
 
/
/
/
 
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
n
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
 
j
o
b
:
 
S
i
m
J
o
b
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
r
e
c
l
a
i
m
(
t
r
u
e
)
;
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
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
 
 
 
 
 
 
 
 
s
e
l
f
.
l
e
n
t
_
j
o
b
s
 
+
=
 
1
;
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
l
e
n
t
_
j
o
b
s
 
=
=
 
E
A
R
L
Y
_
R
E
T
U
R
N
_
R
E
P
O
R
T
_
J
O
B
S
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
p
o
r
t
_
e
a
r
l
y
_
r
e
t
u
r
n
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
 
f
r
a
m
e
 
d
r
a
w
n
 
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
 
i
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
 
f
i
n
d
s
 
i
t
.
 
 
 
 
 
 
 
 
l
e
t
 
c
o
p
y
_
s
t
a
r
t
e
d
 
=
 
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
 
 
 
 
 
 
 
 
s
e
l
f
.
c
a
p
t
u
r
e
_
f
r
a
m
e
(
t
r
u
e
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
p
y
_
c
o
s
t
 
=
 
c
o
p
y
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
 
s
e
l
f
.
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
i
n
s
t
a
l
l
e
d
 
r
u
n
t
i
m
e
"
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
w
o
r
k
e
r
 
 
 
 
 
 
 
 
 
 
 
 
.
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
_
w
i
t
h
(
S
i
m
W
o
r
k
e
r
:
:
s
p
a
w
n
)
 
 
 
 
 
 
 
 
 
 
 
 
.
j
o
b
s
 
 
 
 
 
 
 
 
 
 
 
 
.
p
u
t
(
S
o
m
e
(
(
r
u
n
t
i
m
e
,
 
j
o
b
,
 
s
e
l
f
.
w
a
k
e
.
c
l
o
n
e
(
)
)
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
l
e
n
t
 
=
 
t
r
u
e
;
 
 
 
 
 
 
 
 
t
r
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
L
o
g
 
h
o
w
 
m
a
n
y
 
l
e
n
t
 
j
o
b
s
 
a
 
w
r
i
t
e
 
t
o
o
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
 
c
o
u
n
t
i
n
g
 
 
 
 
/
/
/
 
a
g
a
i
n
.
 
S
u
c
h
 
a
 
j
o
b
 
r
a
n
 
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
i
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
 
t
h
e
 
t
w
o
 
 
 
 
/
/
/
 
d
i
d
 
n
o
t
 
o
v
e
r
l
a
p
;
 
c
o
m
m
o
n
 
o
n
e
s
 
a
r
e
 
w
o
r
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
 
 
 
 
f
n
 
r
e
p
o
r
t
_
e
a
r
l
y
_
r
e
t
u
r
n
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
)
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
l
e
n
t
_
j
o
b
s
 
>
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
s
t
s
 
=
 
s
e
l
f
.
s
n
a
p
s
h
o
t
_
c
o
s
t
s
.
t
a
k
e
(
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
:
 
{
}
 
o
f
 
t
h
e
 
l
a
s
t
 
{
}
 
t
i
c
k
s
 
w
e
r
e
 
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
;
 
\
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
 
c
a
p
t
u
r
e
 
{
:
.
3
}
 
m
s
 
m
e
a
n
 
o
v
e
r
 
{
}
,
 
w
o
r
l
d
 
c
o
p
y
 
{
:
.
3
}
 
m
s
 
m
e
a
n
 
o
v
e
r
 
{
}
"
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
e
a
r
l
y
_
r
e
t
u
r
n
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
l
e
n
t
_
j
o
b
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
s
.
c
a
p
t
u
r
e
_
m
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
s
.
c
a
p
t
u
r
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
s
.
c
o
p
y
_
m
s
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
s
.
c
o
p
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
l
e
n
t
_
j
o
b
s
 
=
 
0
;
 
 
 
 
 
 
 
 
s
e
l
f
.
e
a
r
l
y
_
r
e
t
u
r
n
s
 
=
 
0
;
 
 
 
 
}
 
 
 
 
/
/
/
 
W
a
i
t
 
f
o
r
 
a
 
l
e
n
t
 
r
u
n
t
i
m
e
 
t
o
 
c
o
m
e
 
b
a
c
k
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
 
h
e
r
e
.
 
 
 
 
/
/
/
 
`
e
a
r
l
y
`
 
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
 
i
s
 
n
o
t
 
t
h
e
 
o
n
e
 
c
o
l
l
e
c
t
i
n
g
 
t
h
e
 
j
o
b
'
s
 
r
e
s
u
l
t
.
 
 
 
 
f
n
 
r
e
c
l
a
i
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
 
e
a
r
l
y
:
 
b
o
o
l
)
 
{
 
 
 
 
 
 
 
 
i
f
 
!
s
e
l
f
.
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
 
 
 
 
 
 
 
 
s
e
l
f
.
l
e
n
t
 
=
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
s
e
l
f
.
e
a
r
l
y
_
r
e
t
u
r
n
s
 
+
=
 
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
e
a
r
l
y
)
;
 
 
 
 
 
 
 
 
l
e
t
 
w
a
i
t
_
s
t
a
r
t
e
d
 
=
 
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
 
 
 
 
 
 
 
 
l
e
t
 
(
r
u
n
t
i
m
e
,
 
r
e
s
u
l
t
)
 
=
 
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
e
n
d
e
d
.
t
a
k
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
r
e
t
u
r
n
e
d
)
 
=
>
 
r
e
t
u
r
n
e
d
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
w
o
r
k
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
e
x
p
e
c
t
(
"
a
 
l
e
n
t
 
r
u
n
t
i
m
e
 
h
a
s
 
a
 
w
o
r
k
e
r
"
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
w
a
i
t
(
)
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
w
a
i
t
e
d
 
=
 
w
a
i
t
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
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
u
n
t
i
m
e
 
=
 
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
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
t
i
c
k
 
m
o
v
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
 
p
a
s
t
 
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
 
f
o
u
n
d
,
 
w
h
i
c
h
 
h
a
s
 
d
o
n
e
 
 
 
 
 
 
 
 
/
/
 
i
t
s
 
w
o
r
k
:
 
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
.
 
 
 
 
 
 
 
 
l
e
t
 
d
r
o
p
_
s
t
a
r
t
e
d
 
=
 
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
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
r
g
e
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
 
 
 
 
 
 
 
 
s
e
l
f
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
c
o
p
y
_
c
o
s
t
 
+
 
w
a
i
t
e
d
 
+
 
d
r
o
p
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
 
 
 
 
 
 
 
 
m
a
t
c
h
 
r
e
s
u
l
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
r
e
s
u
l
t
)
 
=
>
 
s
e
l
f
.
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
 
=
 
S
o
m
e
(
r
e
s
u
l
t
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
p
a
n
i
c
)
 
=
>
 
s
t
d
:
:
p
a
n
i
c
:
:
r
e
s
u
m
e
_
u
n
w
i
n
d
(
p
a
n
i
c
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
 
l
a
s
t
 
l
e
n
t
 
j
o
b
'
s
 
r
e
s
u
l
t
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
 
i
f
 
i
t
 
s
t
i
l
l
 
r
u
n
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
&
m
u
t
 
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
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
c
l
a
i
m
(
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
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
.
t
a
k
e
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
s
e
n
d
e
r
s
 
w
h
o
s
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
 
l
e
f
t
 
 
 
 
/
/
/
 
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
t
a
k
e
_
d
e
p
a
r
t
e
d
_
s
e
n
d
e
r
s
`
)
.
 
A
s
k
e
d
 
r
e
a
d
-
o
n
l
y
 
f
i
r
s
t
:
 
m
o
s
t
 
 
 
 
/
/
/
 
p
a
s
s
e
s
 
h
a
v
e
 
n
o
n
e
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
 
d
r
o
p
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
 
n
e
x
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
s
 
a
g
a
i
n
.
 
W
h
i
l
e
 
a
 
j
o
b
 
r
u
n
s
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
 
i
s
 
i
t
s
 
f
r
a
m
e
,
 
 
 
 
/
/
/
 
s
o
 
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
m
e
s
 
b
a
c
k
 
a
n
d
 
i
s
 
a
s
k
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
 
t
a
k
e
_
d
e
p
a
r
t
e
d
_
s
e
n
d
e
r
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
)
 
-
>
 
V
e
c
<
i
8
>
 
{
 
 
 
 
 
 
 
 
i
f
 
!
s
e
l
f
.
l
e
n
t
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
a
s
_
d
e
p
a
r
t
e
d
_
s
e
n
d
e
r
s
(
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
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
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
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
N
e
t
w
o
r
k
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
t
a
k
e
_
d
e
p
a
r
t
e
d
_
s
e
n
d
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
 
 
 
 
}
 
 
 
 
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
 
 
 
 
/
/
/
 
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
)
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
i
t
h
 
n
o
n
e
 
t
o
 
t
a
k
e
 
 
 
 
/
/
/
 
o
r
 
n
o
 
w
o
r
l
d
;
 
a
s
k
e
d
 
r
e
a
d
-
o
n
l
y
 
f
i
r
s
t
,
 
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
t
a
k
e
_
d
e
p
a
r
t
e
d
_
s
e
n
d
e
r
s
`
]
.
 
 
 
 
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
s
 
a
r
e
 
h
a
n
d
-
o
f
f
 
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
 
m
i
n
i
m
a
p
 
t
h
a
t
 
n
o
 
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
,
 
s
o
 
 
 
 
/
/
/
 
t
a
k
i
n
g
 
t
h
e
m
 
k
e
e
p
s
 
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
m
e
s
 
b
a
c
k
 
f
i
r
s
t
,
 
a
s
 
f
o
r
 
a
n
y
 
 
 
 
/
/
/
 
w
r
i
t
e
,
 
b
u
t
 
a
 
f
r
a
m
e
 
c
a
p
t
u
r
e
d
 
s
i
n
c
e
 
s
t
a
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
 
f
n
 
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
&
m
u
t
 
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
 
!
s
e
l
f
.
l
e
n
t
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
!
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
h
a
s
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
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
c
l
a
i
m
(
t
r
u
e
)
;
 
 
 
 
 
 
 
 
s
e
l
f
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
s
_
m
u
t
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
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
)
 
 
 
 
}
 
 
 
 
/
/
/
 
M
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
 
i
n
s
t
a
l
l
e
d
 
r
u
n
t
i
m
e
 
f
o
r
 
o
n
e
 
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
;
 
a
 
l
e
n
t
 
 
 
 
/
/
/
 
r
u
n
t
i
m
e
 
c
o
m
e
s
 
b
a
c
k
 
f
i
r
s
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
r
o
u
t
e
:
 
S
i
m
W
r
i
t
e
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
m
u
t
 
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
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
c
l
a
i
m
(
t
r
u
e
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
r
g
e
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
 
 
 
 
 
 
 
 
s
e
l
f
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
s
_
m
u
t
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
D
r
o
p
 
t
h
e
 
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
:
 
t
h
e
 
w
o
r
l
d
 
m
a
y
 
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
 
c
o
p
y
'
s
 
 
 
 
/
/
/
 
w
o
r
l
d
 
i
s
 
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
 
n
e
x
t
 
c
o
p
y
 
t
o
 
b
r
i
n
g
 
u
p
 
t
o
 
d
a
t
e
 
 
 
 
/
/
/
 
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
.
 
 
 
 
f
n
 
f
o
r
g
e
t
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
 
s
e
l
f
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
f
r
a
m
e
)
 
=
 
s
e
l
f
.
f
r
a
m
e
.
t
a
k
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
.
r
e
t
i
r
e
(
)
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
c
o
p
y
)
 
=
 
s
e
l
f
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
t
a
k
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
s
p
a
r
e
 
=
 
S
o
m
e
(
c
o
p
y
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
 
f
r
a
m
e
 
o
f
 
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
 
b
e
f
o
r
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
 
i
n
 
d
e
b
u
g
 
 
 
 
/
/
/
 
b
u
i
l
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
 
c
o
p
y
 
t
o
o
,
 
s
o
 
e
v
e
r
y
 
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
 
o
f
 
 
 
 
/
/
/
 
t
h
e
 
w
o
r
l
d
.
 
A
 
l
e
n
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
e
p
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
t
s
 
t
i
c
k
 
f
o
u
n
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
 
e
n
s
u
r
e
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
 
s
e
l
f
)
 
{
 
 
 
 
 
 
 
 
i
f
 
!
s
e
l
f
.
l
e
n
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
c
a
p
t
u
r
e
_
f
r
a
m
e
(
c
f
g
!
(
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
i
o
n
s
)
)
;
 
 
 
 
 
 
 
 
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
 
f
r
a
m
e
 
o
f
 
t
h
e
 
h
o
m
e
 
r
u
n
t
i
m
e
,
 
a
n
d
 
w
i
t
h
 
`
w
o
r
l
d
`
 
t
h
e
 
c
o
p
y
 
o
f
 
 
 
 
/
/
/
 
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
i
n
g
 
r
e
a
d
s
 
b
e
s
i
d
e
 
i
t
.
 
 
 
 
f
n
 
c
a
p
t
u
r
e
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
 
s
e
l
f
,
 
w
o
r
l
d
:
 
b
o
o
l
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
_
 
=
 
s
e
l
f
.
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
 
w
o
r
l
d
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
s
e
l
f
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
 
l
e
t
 
(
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
)
)
 
=
 
(
s
e
l
f
.
f
r
a
m
e
.
g
e
t
(
)
,
 
s
e
l
f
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
s
_
m
u
t
(
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
v
i
e
w
e
r
 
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
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
e
u
s
e
 
=
 
s
e
l
f
.
s
p
a
r
e
.
t
a
k
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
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
 
B
o
x
 
s
e
l
e
c
t
i
o
n
 
(
A
d
d
S
e
l
e
c
t
a
b
l
e
 
0
x
0
0
6
D
9
E
F
0
)
 
c
a
n
 
a
s
k
 
f
o
r
 
t
h
e
 
o
r
d
e
r
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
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
 
S
o
r
t
 
w
h
i
l
e
 
t
h
e
 
G
r
o
u
n
d
 
o
b
j
e
c
t
s
 
a
r
e
 
s
t
i
l
l
 
a
t
t
a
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
.
d
i
s
p
l
a
y
_
o
r
d
e
r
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
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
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
 
=
 
S
o
m
e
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
r
u
n
t
i
m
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
c
o
p
y
(
v
i
e
w
e
r
,
 
r
e
u
s
e
)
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
s
t
s
 
=
 
s
e
l
f
.
s
n
a
p
s
h
o
t
_
c
o
s
t
s
.
g
e
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
s
.
c
o
p
y
 
+
=
 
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
;
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
s
.
c
o
p
i
e
s
 
+
=
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
s
n
a
p
s
h
o
t
_
c
o
s
t
s
.
s
e
t
(
c
o
s
t
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
    /// The camera and the pass-by window around it, for the frame's screen
    /// answers. A camera that leaves the standing frame's scope drops that
    /// frame, so the next read captures one for the new view.
    pub(crate) fn set_view(
        &mut self,
        camera: [f32; 2],
        window: crate::app::presentation::instances::PassByWindow,
    ) {
        self.view = Some((camera, window));
        if !self.lent
            && self
                .frame
                .get()
                .is_some_and(|frame| !frame.covers_camera(camera))
        {
            self.forget_frame();
        }
    }

    /// The camera positions the standing frame's scope still covers, while a
    /// tick is lent: the camera may not leave them, or the picture would
    /// show objects the frame did not answer for. A home world drops its
    /// frame instead, so the camera is free there.
    pub(crate) fn frame_camera_limit(&self) -> Option<([f32; 2], [f32; 2])> {
        if !self.lent {
            return None;
        }
        self.frame.get().and_then(|frame| frame.camera_range())
    }

 
 
 
 
/
/
/
 
W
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
 
f
r
a
m
e
 
t
h
e
 
l
e
n
t
 
t
i
c
k
 
s
t
a
r
t
e
d
 
 
 
 
/
/
/
 
f
r
o
m
,
 
e
l
s
e
 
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
'
s
,
 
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
 
s
i
n
c
e
 
t
h
e
 
 
 
 
/
/
/
 
l
a
s
t
 
w
r
i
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
 
f
r
a
m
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
&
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
>
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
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
 
s
e
l
f
.
f
r
a
m
e
.
g
e
t
(
)
.
m
a
p
(
B
o
x
:
:
a
s
_
r
e
f
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
e
l
f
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
s
_
r
e
f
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
e
l
f
.
f
r
a
m
e
.
g
e
t
_
o
r
_
i
n
i
t
(
|
|
 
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
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
m
e
 
=
 
B
o
x
:
:
n
e
w
(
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
c
a
p
t
u
r
e
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
t
i
m
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
e
l
f
.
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
s
t
a
t
u
s
_
r
o
w
s
,
                self.view.map(|(camera, window)| (window, camera)),
 
 
 
 
 
 
 
 
 
 
 
 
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
s
t
s
 
=
 
s
e
l
f
.
s
n
a
p
s
h
o
t
_
c
o
s
t
s
.
g
e
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
s
.
c
a
p
t
u
r
e
 
+
=
 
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
;
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
s
.
c
a
p
t
u
r
e
s
 
+
=
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
s
n
a
p
s
h
o
t
_
c
o
s
t
s
.
s
e
t
(
c
o
s
t
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
 
 
 
 
 
 
 
 
}
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
H
a
v
e
 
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
 
o
f
 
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
n
s
w
e
r
 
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
b
a
r
'
s
 
`
t
y
p
e
s
`
 
 
 
 
/
/
/
 
t
o
o
 
(
`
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
:
:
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
`
)
.
 
A
 
h
o
m
e
 
f
r
a
m
e
 
c
a
p
t
u
r
e
d
 
 
 
 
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
 
o
n
e
 
o
f
 
t
h
e
m
 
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
 
s
o
 
t
h
e
 
n
e
x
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
s
 
i
t
;
 
a
 
l
e
n
t
 
 
 
 
/
/
/
 
t
i
c
k
'
s
 
f
r
a
m
e
 
s
t
a
n
d
s
,
 
a
s
 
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
 
a
d
d
s
 
t
y
p
e
s
 
o
n
l
y
 
f
r
o
m
 
a
 
t
i
c
k
 
t
h
a
t
 
 
 
 
/
/
/
 
h
a
s
 
c
o
m
e
 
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
m
u
t
 
s
e
l
f
,
 
t
y
p
e
s
:
 
&
S
i
d
e
b
a
r
T
y
p
e
s
)
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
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
.
c
o
v
e
r
s
(
t
y
p
e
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
 
 
 
 
 
 
 
 
s
e
l
f
.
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
 
=
 
s
e
l
f
.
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
.
u
n
i
o
n
(
t
y
p
e
s
)
;
 
 
 
 
 
 
 
 
i
f
 
!
s
e
l
f
.
l
e
n
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
r
g
e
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
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
H
a
v
e
 
f
r
a
m
e
s
 
c
a
p
t
u
r
e
 
V
E
R
A
'
s
 
C
o
n
v
e
n
i
e
n
c
e
 
H
e
l
p
 
s
t
a
t
u
s
 
r
o
w
s
,
 
o
r
 
s
t
o
p
.
 
 
 
 
/
/
/
 
A
 
h
o
m
e
 
f
r
a
m
e
 
c
a
p
t
u
r
e
d
 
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
 
s
o
 
t
h
e
 
n
e
x
t
 
r
e
a
d
 
 
 
 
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
 
i
t
;
 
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
 
f
r
a
m
e
 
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
 
t
h
e
 
t
i
c
k
 
c
o
m
e
s
 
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
 
s
h
o
w
_
s
t
a
t
u
s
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
 
s
e
l
f
,
 
o
n
:
 
b
o
o
l
)
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
s
t
a
t
u
s
_
r
o
w
s
 
=
=
 
o
n
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
s
t
a
t
u
s
_
r
o
w
s
 
=
 
o
n
;
 
 
 
 
 
 
 
 
i
f
 
!
s
e
l
f
.
l
e
n
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
r
g
e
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
 
l
a
s
t
 
l
e
n
t
 
j
o
b
 
c
o
s
t
 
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
 
t
o
 
w
e
i
g
h
 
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
 
t
i
c
k
 
 
 
 
/
/
/
 
i
t
 
f
r
e
e
d
 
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
 
f
r
o
m
:
 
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
 
a
n
d
 
d
r
o
p
,
 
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
 
 
 
 
/
/
/
 
f
o
r
 
a
 
j
o
b
 
t
h
a
t
 
w
a
s
 
n
o
t
 
b
a
c
k
 
w
h
e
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
 
n
e
e
d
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
 
A
 
 
 
 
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
 
t
h
a
t
 
r
u
n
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
i
s
 
o
n
e
,
 
o
n
 
a
 
b
u
s
y
 
m
a
c
h
i
n
e
 
 
 
 
/
/
/
 
o
r
 
a
 
s
l
o
w
e
r
 
c
o
r
e
,
 
s
h
o
w
s
 
u
p
 
i
n
 
t
h
a
t
 
w
a
i
t
.
 
`
N
o
n
e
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
 
f
i
r
s
t
 
j
o
b
 
 
 
 
/
/
/
 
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
 
i
s
 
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
D
u
r
a
t
i
o
n
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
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
 
b
e
s
i
d
e
 
[
`
S
e
l
f
:
:
f
r
a
m
e
`
]
:
 
i
t
s
 
c
o
p
y
 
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
 
 
 
 
/
/
/
 
o
b
j
e
c
t
s
 
w
h
i
l
e
 
o
n
e
 
s
t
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
 
c
u
r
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
 
e
l
s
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
.
 
 
 
 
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
 
a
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
n
t
a
t
i
o
n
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
 
{
 
 
 
 
 
 
 
 
s
e
l
f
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
o
r
(
s
e
l
f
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
s
_
r
e
f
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
 
[
`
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
T
i
c
k
`
]
 
r
o
u
t
e
:
 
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
e
d
 
r
u
n
t
i
m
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
 
 
 
 
/
/
/
 
o
w
n
e
r
 
i
t
s
 
t
i
c
k
 
b
o
r
r
o
w
s
 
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
 
q
u
e
u
e
 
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
o
g
e
t
h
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
&
m
u
t
 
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
(
&
m
u
t
 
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
 
&
m
u
t
 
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
)
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
c
l
a
i
m
(
t
r
u
e
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
r
g
e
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
 
r
u
n
t
i
m
e
 
=
 
s
e
l
f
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
s
_
m
u
t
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
r
u
n
t
i
m
e
,
 
&
m
u
t
 
s
e
l
f
.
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
]
 
f
o
r
 
a
 
t
i
c
k
 
a
b
o
u
t
 
t
o
 
b
e
 
l
e
n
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
l
e
n
d
`
]
)
:
 
 
 
 
/
/
/
 
t
h
e
 
f
r
a
m
e
 
s
t
a
n
d
s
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
s
t
e
a
d
 
o
f
 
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
.
 
B
e
f
o
r
e
 
i
t
 
l
e
a
v
e
s
,
 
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
 
w
h
a
t
 
n
o
 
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
:
 
t
h
e
 
u
n
i
t
 
v
o
i
c
e
 
v
i
s
i
t
 
 
 
 
/
/
/
 
i
n
t
e
r
e
s
t
,
 
t
h
e
 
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
 
a
n
d
 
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
 
s
w
i
t
c
h
 
 
 
 
/
/
/
 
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
`
'
s
 
t
h
r
e
a
d
e
d
 
d
i
s
p
a
t
c
h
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
&
m
u
t
 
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
(
&
m
u
t
 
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
 
&
m
u
t
 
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
)
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
c
l
a
i
m
(
t
r
u
e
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
 
s
e
l
f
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
s
_
m
u
t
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
r
u
n
t
i
m
e
,
 
&
m
u
t
 
s
e
l
f
.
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
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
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
 
t
h
e
 
t
i
c
k
 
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
 
c
o
m
p
a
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
 
c
h
e
c
k
s
u
m
_
h
i
s
t
o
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
 
&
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
h
e
c
k
s
u
m
H
i
s
t
o
r
y
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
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
.
c
h
e
c
k
s
u
m
_
h
i
s
t
o
r
y
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
I
n
s
t
a
l
l
 
`
r
u
n
t
i
m
e
`
 
i
n
 
p
l
a
c
e
 
o
f
 
a
n
y
 
c
u
r
r
e
n
t
 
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
 
i
n
s
t
a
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
)
 
{
 
 
 
 
 
 
 
 
/
/
 
A
 
j
o
b
'
s
 
r
e
s
u
l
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
 
w
o
r
l
d
 
i
t
 
r
a
n
 
o
n
.
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
c
l
a
i
m
(
t
r
u
e
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
p
o
r
t
_
e
a
r
l
y
_
r
e
t
u
r
n
s
(
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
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
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
s
e
l
f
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
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
u
n
t
i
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
;
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
r
g
e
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
 
 
 
 
 
 
 
 
s
e
l
f
.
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
 
=
 
S
i
d
e
b
a
r
T
y
p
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
 
 
 
 
 
 
 
 
s
e
l
f
.
s
p
a
r
e
 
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
 
f
i
r
s
t
 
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
o
r
l
d
 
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
,
 
t
e
n
s
 
o
f
 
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
 
 
 
 
 
 
 
 
/
/
 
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
 
T
a
k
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
s
,
 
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
 
 
 
 
 
 
 
 
/
/
 
t
i
c
k
 
o
n
l
y
 
b
r
i
n
g
s
 
i
t
 
u
p
 
t
o
 
d
a
t
e
.
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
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
e
l
f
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
 
v
i
e
w
e
r
 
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
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
s
p
a
r
e
 
=
 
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
(
v
i
e
w
e
r
,
 
N
o
n
e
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
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
m
o
v
e
 
a
n
d
 
r
e
t
u
r
n
 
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
e
d
 
r
u
n
t
i
m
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
(
&
m
u
t
 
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
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
c
l
a
i
m
(
t
r
u
e
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
p
o
r
t
_
e
a
r
l
y
_
r
e
t
u
r
n
s
(
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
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
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
s
e
l
f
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
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
s
e
l
f
.
f
o
r
g
e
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
 
 
 
 
 
 
 
 
s
e
l
f
.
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
 
=
 
S
i
d
e
b
a
r
T
y
p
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
 
 
 
 
 
 
 
 
s
e
l
f
.
s
p
a
r
e
 
=
 
N
o
n
e
;
 
 
 
 
 
 
 
 
s
e
l
f
.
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
(
)
 
 
 
 
}
}
/
/
/
 
A
 
q
u
e
s
t
i
o
n
 
a
b
o
u
t
 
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
 
d
r
a
w
 
a
s
k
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
 
(
a
 
c
u
r
s
o
r
'
s
/
/
/
 
p
r
e
v
i
e
w
,
 
a
 
h
o
v
e
r
)
:
 
a
n
s
w
e
r
e
d
 
w
h
i
l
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
 
h
o
m
e
 
a
n
d
 
t
h
e
 
a
n
s
w
e
r
 
k
e
p
t
/
/
/
 
i
n
 
`
k
e
p
t
`
,
 
w
h
i
c
h
 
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
/
/
/
 
E
a
c
h
 
o
n
e
 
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
/
/
/
 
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
 
s
o
 
a
 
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
 
i
s
 
o
n
e
 
t
i
c
k
 
o
l
d
 
a
t
/
/
/
 
m
o
s
t
 
e
v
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
.
 
`
k
e
p
t
`
 
i
s
 
a
 
c
e
l
l
 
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
 
d
r
a
w
s
/
/
/
 
t
h
a
t
 
a
s
k
 
h
o
l
d
 
t
h
e
 
a
p
p
 
s
t
a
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
&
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
<
T
:
 
C
l
o
n
e
>
(
 
 
 
 
h
o
s
t
:
 
&
S
i
m
H
o
s
t
,
 
 
 
 
k
e
p
t
:
 
&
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
R
e
f
C
e
l
l
<
T
>
,
 
 
 
 
a
s
k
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
 
T
,
)
 
-
>
 
T
 
{
 
 
 
 
i
f
 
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
 
{
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
k
e
p
t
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
l
o
n
e
(
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
a
n
s
w
e
r
 
=
 
a
s
k
(
)
;
 
 
 
 
*
k
e
p
t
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
 
=
 
a
n
s
w
e
r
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
n
s
w
e
r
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
n
a
p
s
h
o
t
s
 
c
o
s
t
 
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
 
r
e
p
o
r
t
/
/
/
 
(
[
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
r
e
p
o
r
t
_
e
a
r
l
y
_
r
e
t
u
r
n
s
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
s
t
r
u
c
t
 
S
n
a
p
s
h
o
t
C
o
s
t
s
 
{
 
 
 
 
c
a
p
t
u
r
e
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
 
 
 
 
c
a
p
t
u
r
e
s
:
 
u
3
2
,
 
 
 
 
c
o
p
y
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
 
 
 
 
c
o
p
i
e
s
:
 
u
3
2
,
}
i
m
p
l
 
S
n
a
p
s
h
o
t
C
o
s
t
s
 
{
 
 
 
 
f
n
 
c
a
p
t
u
r
e
_
m
s
(
s
e
l
f
)
 
-
>
 
f
6
4
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
c
a
p
t
u
r
e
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
6
4
(
)
 
*
 
1
0
0
0
.
0
 
/
 
f
6
4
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
c
a
p
t
u
r
e
s
.
m
a
x
(
1
)
)
 
 
 
 
}
 
 
 
 
f
n
 
c
o
p
y
_
m
s
(
s
e
l
f
)
 
-
>
 
f
6
4
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
c
o
p
y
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
6
4
(
)
 
*
 
1
0
0
0
.
0
 
/
 
f
6
4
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
c
o
p
i
e
s
.
m
a
x
(
1
)
)
 
 
 
 
}
}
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
a
d
e
d
 
b
r
o
w
s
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
o
s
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
 
n
e
v
e
r
 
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
,
 
"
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
"
)
.
c
o
n
s
t
 
B
R
O
W
S
E
R
_
T
H
R
E
A
D
S
:
 
b
o
o
l
 
=
 
c
f
g
!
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
-
t
h
r
e
a
d
s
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
;
/
/
/
 
H
o
w
 
m
a
n
y
 
l
e
n
t
 
j
o
b
s
 
p
a
s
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
 
l
o
g
 
l
i
n
e
s
 
o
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
s
.
c
o
n
s
t
 
E
A
R
L
Y
_
R
E
T
U
R
N
_
R
E
P
O
R
T
_
J
O
B
S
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
 
r
u
n
s
 
e
a
c
h
 
l
e
n
t
 
j
o
b
 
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
.
/
/
/
 
I
t
 
e
n
d
s
 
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
 
d
r
o
p
s
 
i
t
.
s
t
r
u
c
t
 
S
i
m
W
o
r
k
e
r
 
{
 
 
 
 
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
 
j
o
b
 
a
n
d
 
w
h
o
 
t
o
 
w
a
k
e
 
w
h
e
n
 
i
t
 
e
n
d
s
;
 
`
N
o
n
e
`
 
e
n
d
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
.
 
 
 
 
j
o
b
s
:
 
A
r
c
<
H
a
n
d
o
f
f
<
O
p
t
i
o
n
<
L
e
n
t
J
o
b
>
>
>
,
 
 
 
 
r
e
t
u
r
n
e
d
:
 
A
r
c
<
H
a
n
d
o
f
f
<
R
e
t
u
r
n
e
d
>
>
,
 
 
 
 
/
/
/
 
B
r
o
w
s
e
r
:
 
s
e
t
 
b
y
 
t
h
e
 
W
e
b
 
W
o
r
k
e
r
 
o
n
c
e
 
i
t
 
r
u
n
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
 
t
a
k
e
 
a
 
m
o
m
e
n
t
 
 
 
 
/
/
/
 
a
f
t
e
r
 
[
`
S
e
l
f
:
:
s
p
a
w
n
`
]
 
o
r
 
n
e
v
e
r
 
h
a
p
p
e
n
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
]
 
 
 
 
r
e
a
d
y
:
 
A
r
c
<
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
B
o
o
l
>
,
 
 
 
 
/
/
/
 
B
r
o
w
s
e
r
:
 
`
r
e
a
d
y
`
 
a
s
 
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
o
u
n
d
 
i
t
,
 
s
o
 
o
n
e
 
p
a
s
s
'
s
 
f
r
a
m
e
s
 
 
 
 
/
/
/
 
a
g
r
e
e
 
o
n
 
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
 
c
a
n
 
b
e
 
l
e
n
t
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
]
 
 
 
 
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
}
i
m
p
l
 
S
i
m
W
o
r
k
e
r
 
{
 
 
 
 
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
-
t
h
r
e
a
d
s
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
 
 
 
 
f
n
 
s
p
a
w
n
(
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
 
(
j
o
b
s
,
 
r
e
t
u
r
n
e
d
)
 
=
 
(
A
r
c
:
:
n
e
w
(
H
a
n
d
o
f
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
)
,
 
A
r
c
:
:
n
e
w
(
H
a
n
d
o
f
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
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
j
o
b
_
q
u
e
u
e
,
 
s
e
n
d
_
b
a
c
k
)
 
=
 
(
A
r
c
:
:
c
l
o
n
e
(
&
j
o
b
s
)
,
 
A
r
c
:
:
c
l
o
n
e
(
&
r
e
t
u
r
n
e
d
)
)
;
 
 
 
 
 
 
 
 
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
B
u
i
l
d
e
r
:
:
n
e
w
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
m
e
(
"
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
.
i
n
t
o
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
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
 
s
i
z
e
:
 
a
 
t
i
c
k
 
r
e
c
u
r
s
e
s
 
a
s
 
d
e
e
p
 
t
h
e
r
e
.
 
 
 
 
 
 
 
 
 
 
 
 
.
s
t
a
c
k
_
s
i
z
e
(
8
 
<
<
 
2
0
)
 
 
 
 
 
 
 
 
 
 
 
 
.
s
p
a
w
n
(
m
o
v
e
 
|
|
 
r
u
n
_
j
o
b
s
(
&
j
o
b
_
q
u
e
u
e
,
 
&
s
e
n
d
_
b
a
c
k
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
a
r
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
"
)
;
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
j
o
b
s
,
 
r
e
t
u
r
n
e
d
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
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
 
h
a
s
 
n
o
 
`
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
`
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
 
s
h
a
r
i
n
g
 
 
 
 
/
/
/
 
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
 
s
t
a
c
k
 
s
i
z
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
]
 
 
 
 
f
n
 
s
p
a
w
n
(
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
 
(
j
o
b
s
,
 
r
e
t
u
r
n
e
d
)
 
=
 
(
A
r
c
:
:
n
e
w
(
H
a
n
d
o
f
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
)
,
 
A
r
c
:
:
n
e
w
(
H
a
n
d
o
f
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
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
j
o
b
_
q
u
e
u
e
,
 
s
e
n
d
_
b
a
c
k
)
 
=
 
(
A
r
c
:
:
c
l
o
n
e
(
&
j
o
b
s
)
,
 
A
r
c
:
:
c
l
o
n
e
(
&
r
e
t
u
r
n
e
d
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
e
a
d
y
 
=
 
A
r
c
:
:
n
e
w
(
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
B
o
o
l
:
:
n
e
w
(
f
a
l
s
e
)
)
;
 
 
 
 
 
 
 
 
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
 
A
r
c
:
:
c
l
o
n
e
(
&
r
e
a
d
y
)
;
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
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
:
:
s
p
a
w
n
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
m
o
v
e
 
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
t
a
r
t
e
d
.
s
t
o
r
e
(
t
r
u
e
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
e
a
s
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
_
j
o
b
s
(
&
j
o
b
_
q
u
e
u
e
,
 
&
s
e
n
d
_
b
a
c
k
)
;
 
 
 
 
 
 
 
 
}
)
)
;
 
 
 
 
 
 
 
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
 
 
 
 
j
o
b
s
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
a
d
y
,
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
n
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
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
W
a
i
t
 
f
o
r
 
t
h
e
 
l
e
n
t
 
r
u
n
t
i
m
e
 
t
o
 
c
o
m
e
 
b
a
c
k
.
 
 
 
 
f
n
 
w
a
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
 
R
e
t
u
r
n
e
d
 
{
 
 
 
 
 
 
 
 
/
/
 
A
 
w
a
i
t
 
o
n
 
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
 
t
r
a
p
s
 
o
n
 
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
,
 
s
o
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
r
a
r
e
 
w
r
i
t
e
 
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
 
t
i
c
k
 
b
a
c
k
 
t
h
e
r
e
 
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
 
i
t
 
e
n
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
]
 
 
 
 
 
 
 
 
l
o
o
p
 
{
            if let Some(returned) = self.returned.take() {
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
r
e
t
u
r
n
e
d
;
 
 
 
 
 
 
 
 
 
 
 
 
}
            crate::web::sim_worker::raise_worker_panic();
 
 
 
 
 
 
 
 
 
 
 
 
s
t
d
:
:
h
i
n
t
:
:
s
p
i
n
_
l
o
o
p
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
-
t
h
r
e
a
d
s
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
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
t
u
r
n
e
d
.
w
a
i
t
(
)
 
 
 
 
}
}
i
m
p
l
 
D
r
o
p
 
f
o
r
 
S
i
m
W
o
r
k
e
r
 
{
 
 
 
 
f
n
 
d
r
o
p
(
&
m
u
t
 
s
e
l
f
)
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
j
o
b
s
.
p
u
t
(
N
o
n
e
)
;
 
 
 
 
}
}
t
y
p
e
 
L
e
n
t
J
o
b
 
=
 
(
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
 
S
i
m
J
o
b
,
 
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
W
a
k
e
>
)
;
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
 
t
h
r
e
a
d
'
s
 
l
o
o
p
.
f
n
 
r
u
n
_
j
o
b
s
(
j
o
b
s
:
 
&
H
a
n
d
o
f
f
<
O
p
t
i
o
n
<
L
e
n
t
J
o
b
>
>
,
 
r
e
t
u
r
n
e
d
:
 
&
H
a
n
d
o
f
f
<
R
e
t
u
r
n
e
d
>
)
 
{
 
 
 
 
w
h
i
l
e
 
l
e
t
 
S
o
m
e
(
(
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
,
 
j
o
b
,
 
w
a
k
e
)
)
 
=
 
j
o
b
s
.
w
a
i
t
(
)
 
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
 
s
t
d
:
:
p
a
n
i
c
:
:
c
a
t
c
h
_
u
n
w
i
n
d
(
s
t
d
:
:
p
a
n
i
c
:
:
A
s
s
e
r
t
U
n
w
i
n
d
S
a
f
e
(
|
|
 
j
o
b
(
&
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
)
)
)
;
 
 
 
 
 
 
 
 
/
/
 
F
o
r
 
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
 
T
h
r
e
a
d
s
 
r
o
w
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
i
n
 
t
h
r
e
a
d
 
 
 
 
 
 
 
 
/
/
 
c
a
n
 
r
e
a
d
 
i
t
 
f
o
r
 
t
h
i
s
 
j
o
b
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
t
h
r
e
a
d
_
l
o
a
d
:
:
n
o
t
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
;
 
 
 
 
 
 
 
 
r
e
t
u
r
n
e
d
.
p
u
t
(
(
r
u
n
t
i
m
e
,
 
r
e
s
u
l
t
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
w
a
k
e
)
 
=
 
w
a
k
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
w
a
k
e
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
O
n
e
 
v
a
l
u
e
 
a
t
 
a
 
t
i
m
e
 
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
/
/
/
 
I
t
s
 
l
o
c
k
 
s
p
i
n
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
 
w
a
i
t
i
n
g
 
o
n
 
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
/
/
/
 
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
;
 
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
 
m
a
y
 
w
a
i
t
 
t
h
e
r
e
 
o
n
 
a
 
l
o
c
k
 
o
f
/
/
/
 
i
t
s
 
o
w
n
.
 
O
n
l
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
 
t
h
r
e
a
d
 
a
n
d
 
d
e
s
k
t
o
p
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
w
a
i
t
`
]
.
s
t
r
u
c
t
 
H
a
n
d
o
f
f
<
T
>
 
{
 
 
 
 
v
a
l
u
e
:
 
M
u
t
e
x
<
O
p
t
i
o
n
<
T
>
>
,
 
 
 
 
f
i
l
l
e
d
:
 
C
o
n
d
v
a
r
,
}
i
m
p
l
<
T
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
 
H
a
n
d
o
f
f
<
T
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
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
a
l
u
e
:
 
M
u
t
e
x
:
:
n
e
w
(
N
o
n
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
f
i
l
l
e
d
:
 
C
o
n
d
v
a
r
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
<
T
>
 
H
a
n
d
o
f
f
<
T
>
 
{
 
 
 
 
f
n
 
p
u
t
(
&
s
e
l
f
,
 
v
a
l
u
e
:
 
T
)
 
{
 
 
 
 
 
 
 
 
*
s
e
l
f
.
v
a
l
u
e
.
l
o
c
k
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
P
o
i
s
o
n
E
r
r
o
r
:
:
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
)
 
=
 
S
o
m
e
(
v
a
l
u
e
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
f
i
l
l
e
d
.
n
o
t
i
f
y
_
o
n
e
(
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
,
 
i
f
 
o
n
e
 
w
a
s
 
p
u
t
 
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
 
t
a
k
e
.
 
 
 
 
f
n
 
t
a
k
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
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
v
a
l
u
e
 
 
 
 
 
 
 
 
 
 
 
 
.
l
o
c
k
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
P
o
i
s
o
n
E
r
r
o
r
:
:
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
)
 
 
 
 
 
 
 
 
 
 
 
 
.
t
a
k
e
(
)
 
 
 
 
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
 
v
a
l
u
e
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
.
 
 
 
 
f
n
 
w
a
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
 
T
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
v
a
l
u
e
 
=
 
s
e
l
f
.
v
a
l
u
e
.
l
o
c
k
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
P
o
i
s
o
n
E
r
r
o
r
:
:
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
)
;
 
 
 
 
 
 
 
 
l
o
o
p
 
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
v
a
l
u
e
)
 
=
 
v
a
l
u
e
.
t
a
k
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
 
v
a
l
u
e
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
v
a
l
u
e
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
l
l
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
w
a
i
t
(
v
a
l
u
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
P
o
i
s
o
n
E
r
r
o
r
:
:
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
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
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
s
 
c
a
n
 
t
i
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
:
 
i
n
 
e
v
e
r
y
/
/
/
 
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
,
 
a
n
d
 
i
n
 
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
 
o
n
l
y
 
i
n
 
i
t
s
 
t
h
r
e
a
d
e
d
 
b
u
i
l
d
,
 
o
n
c
e
 
t
h
e
/
/
/
 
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
 
(
[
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
`
]
)
 
a
n
d
 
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
 
a
s
k
s
 
f
o
r
 
i
t
/
/
/
 
(
[
`
s
e
t
_
b
r
o
w
s
e
r
_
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
`
]
)
.
 
U
n
i
t
 
t
e
s
t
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
 
t
o
o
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
/
/
/
 
w
o
r
l
d
 
s
t
r
a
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
 
f
r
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
 
o
w
n
 
t
e
s
t
s
 
c
o
v
e
r
 
l
e
n
d
i
n
g
.
f
n
 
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
(
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
(
!
c
f
g
!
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
)
)
 
|
|
 
B
R
O
W
S
E
R
_
T
H
R
E
A
D
S
)
 
 
 
 
 
 
 
 
&
&
 
!
c
f
g
!
(
t
e
s
t
)
 
 
 
 
 
 
 
 
&
&
 
b
r
o
w
s
e
r
_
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
(
)
 
!
=
 
S
o
m
e
(
"
0
"
)
}
/
/
/
 
T
h
e
 
p
a
g
e
'
s
 
s
e
t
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
 
b
r
o
w
s
e
r
'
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
/
/
/
 
(
`
w
e
b
:
:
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
)
:
 
`
0
`
,
 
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
,
 
k
e
e
p
s
 
i
t
 
o
f
f
;
 
`
1
`
 
l
e
n
d
s
/
/
/
 
a
 
f
r
a
m
e
 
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
 
t
i
m
e
;
 
`
a
l
w
a
y
s
`
 
l
e
n
d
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
/
/
/
 
t
h
e
 
w
o
r
k
e
r
 
c
a
n
 
t
a
k
e
.
 
T
h
e
 
f
i
r
s
t
 
r
e
a
d
 
f
i
x
e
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
 
h
a
s
 
n
o
 
s
e
t
t
i
n
g
.
f
n
 
b
r
o
w
s
e
r
_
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
(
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
>
 
{
 
 
 
 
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
]
 
 
 
 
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
B
R
O
W
S
E
R
_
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
.
g
e
t
_
o
r
_
i
n
i
t
(
|
|
 
"
0
"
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
a
s
_
s
t
r
(
)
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
-
t
h
r
e
a
d
s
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
 
 
 
 
N
o
n
e
}
/
/
/
 
T
h
e
 
p
a
g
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
-
t
h
r
e
a
d
 
s
e
t
t
i
n
g
 
(
`
w
e
b
:
:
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
)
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
]
s
t
a
t
i
c
 
B
R
O
W
S
E
R
_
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
O
n
c
e
L
o
c
k
<
S
t
r
i
n
g
>
 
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
O
n
c
e
L
o
c
k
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
/
 
S
e
t
 
t
h
e
 
p
a
g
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
-
t
h
r
e
a
d
 
s
e
t
t
i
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
e
 
e
n
g
i
n
e
 
f
i
r
s
t
 
r
e
a
d
s
/
/
/
 
i
t
;
 
a
 
l
a
t
e
r
 
c
a
l
l
 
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
c
f
g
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
-
t
h
r
e
a
d
s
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
b
r
o
w
s
e
r
_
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
(
v
a
l
u
e
:
 
&
s
t
r
)
 
{
 
 
 
 
l
e
t
 
_
 
=
 
B
R
O
W
S
E
R
_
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
.
s
e
t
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
o
w
n
e
d
(
)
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
 
a
 
f
r
a
m
e
 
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
 
w
o
r
k
e
r
 
c
a
n
 
t
a
k
e
 
g
o
e
s
 
t
o
 
i
t
 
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
/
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
 
t
h
e
 
p
a
g
e
'
s
 
`
a
l
w
a
y
s
`
,
 
f
o
r
/
/
/
 
e
x
e
r
c
i
s
i
n
g
 
t
h
e
 
w
o
r
k
e
r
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
 
a
 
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
 
t
h
e
/
/
/
 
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
i
m
e
 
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
 
-
>
 
b
o
o
l
 
{
 
 
 
 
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
(
)
 
&
&
 
b
r
o
w
s
e
r
_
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
(
)
 
=
=
 
S
o
m
e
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
}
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
 
m
o
v
e
s
 
t
h
e
 
h
o
s
t
 
o
n
t
o
 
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
;
 
i
t
 
m
u
s
t
 
s
t
a
y
 
S
e
n
d
.
c
o
n
s
t
 
_
:
 
(
)
 
=
 
{
 
 
 
 
c
o
n
s
t
 
f
n
 
a
s
s
e
r
t
_
s
e
n
d
<
T
:
 
S
e
n
d
>
(
)
 
{
}
 
 
 
 
a
s
s
e
r
t
_
s
e
n
d
:
:
<
S
i
m
H
o
s
t
>
(
)
;
}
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
{
C
h
e
c
k
s
u
m
M
i
s
m
a
t
c
h
,
 
F
r
a
m
e
I
n
f
o
,
 
F
r
a
m
e
I
n
f
o
C
o
m
p
a
r
e
G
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
]
 
 
 
 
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
u
r
n
i
n
g
_
t
o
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
c
a
n
_
w
r
i
t
e
_
r
u
l
e
s
_
w
h
i
l
e
_
t
h
e
_
o
l
d
_
f
r
a
m
e
_
i
s
_
b
e
i
n
g
_
f
r
e
e
d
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
o
n
_
s
i
n
g
l
e
_
w
o
r
k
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
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
)
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
e
n
s
u
r
e
_
f
r
a
m
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
S
c
o
r
e
 
C
o
n
t
i
n
u
e
 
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
 
s
c
e
n
a
r
i
o
 
a
n
d
 
t
h
e
 
S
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
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
w
r
i
t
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
 
m
a
t
c
h
'
s
 
R
u
l
e
s
.
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
L
i
f
e
c
y
c
l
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
t
i
r
e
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
s
t
a
r
t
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
R
u
l
e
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
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
_
r
u
l
e
s
 
=
 
&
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
;
 
 
 
 
 
 
 
 
}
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
_
l
e
n
t
_
r
u
n
t
i
m
e
_
s
e
r
v
e
s
_
r
e
a
d
s
_
f
r
o
m
_
t
h
e
_
f
r
a
m
e
_
u
n
t
i
l
_
a
_
w
r
i
t
e
_
t
a
k
e
s
_
i
t
_
b
a
c
k
(
)
 
{
 
 
 
 
 
 
 
 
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
)
)
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
T
i
c
k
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
7
)
;
 
 
 
 
 
 
 
 
/
/
 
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
 
t
h
e
 
j
o
b
 
f
i
n
d
s
 
i
t
.
 
 
 
 
 
 
 
 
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
8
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
4
1
_
u
3
2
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
)
;
 
 
 
 
 
 
 
 
/
/
 
W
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
 
t
h
e
 
j
o
b
 
h
a
s
 
f
i
n
i
s
h
e
d
,
 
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
 
f
r
a
m
e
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
o
s
t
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
 
7
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
i
v
e
 
=
 
h
o
s
t
.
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
C
o
m
m
a
n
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
i
v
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
h
o
s
t
.
l
e
n
t
_
j
o
b
s
,
 
h
o
s
t
.
e
a
r
l
y
_
r
e
t
u
r
n
s
)
,
 
(
1
,
 
1
)
)
;
 
 
 
 
 
 
 
 
/
/
 
B
a
c
k
 
h
o
m
e
,
 
t
h
e
 
j
o
b
'
s
 
f
r
a
m
e
 
i
s
 
g
o
n
e
 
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
 
w
o
r
l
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
h
o
s
t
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
 
8
)
;
 
 
 
 
 
 
 
 
/
/
 
W
h
a
t
 
i
t
 
c
o
s
t
 
i
s
 
k
n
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
 
o
n
,
 
u
n
t
i
l
 
a
n
o
t
h
e
r
 
s
c
e
n
a
r
i
o
.
 
 
 
 
 
 
 
 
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
_
c
o
s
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
)
;
 
 
 
 
 
 
 
 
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
u
3
2
>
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
,
 
4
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
 
 
 
 
 
 
 
 
/
/
 
A
 
j
o
b
 
i
t
s
 
o
w
n
e
r
 
c
o
l
l
e
c
t
s
 
i
s
 
n
o
t
 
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
_
|
 
B
o
x
:
:
n
e
w
(
(
)
)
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
_
e
q
!
(
(
h
o
s
t
.
l
e
n
t
_
j
o
b
s
,
 
h
o
s
t
.
e
a
r
l
y
_
r
e
t
u
r
n
s
)
,
 
(
2
,
 
1
)
)
;
 
 
 
 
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
 
a
n
s
w
e
r
s
 
e
v
e
r
y
 
t
y
p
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
 
h
a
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
 
s
c
e
n
a
r
i
o
.
 
A
 
 
 
 
/
/
/
 
n
e
w
 
o
n
e
 
d
r
o
p
s
 
a
 
h
o
m
e
 
f
r
a
m
e
 
b
u
t
 
n
o
t
 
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
,
 
w
h
o
s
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
 
 
 
 
/
/
/
 
a
n
s
w
e
r
s
 
i
t
;
 
a
n
o
t
h
e
r
 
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
 
w
i
t
h
 
n
o
n
e
 
a
s
k
e
d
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
n
e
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
t
y
p
e
_
d
r
o
p
s
_
a
_
h
o
m
e
_
f
r
a
m
e
_
a
n
d
_
w
a
i
t
s
_
o
u
t
_
a
_
l
e
n
t
_
o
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
 
(
a
,
 
b
,
 
c
)
 
=
 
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
"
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
(
"
B
"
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
(
"
C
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
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
n
s
w
e
r
e
d
 
=
 
|
h
o
s
t
:
 
&
S
i
m
H
o
s
t
|
 
h
o
s
t
.
f
r
a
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
c
e
n
e
.
u
i
.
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
)
.
c
l
o
n
e
(
)
;
 
 
 
 
 
 
 
 
h
o
s
t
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
S
i
d
e
b
a
r
T
y
p
e
s
:
:
o
f
(
[
a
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
a
n
s
w
e
r
e
d
(
&
h
o
s
t
)
,
 
S
i
d
e
b
a
r
T
y
p
e
s
:
:
o
f
(
[
a
]
)
)
;
 
 
 
 
 
 
 
 
h
o
s
t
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
S
i
d
e
b
a
r
T
y
p
e
s
:
:
o
f
(
[
b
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
a
n
s
w
e
r
e
d
(
&
h
o
s
t
)
,
 
S
i
d
e
b
a
r
T
y
p
e
s
:
:
o
f
(
[
a
,
 
b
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
_
|
 
B
o
x
:
:
n
e
w
(
(
)
)
)
)
)
;
 
 
 
 
 
 
 
 
h
o
s
t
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
S
i
d
e
b
a
r
T
y
p
e
s
:
:
o
f
(
[
c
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
a
n
s
w
e
r
e
d
(
&
h
o
s
t
)
,
 
S
i
d
e
b
a
r
T
y
p
e
s
:
:
o
f
(
[
a
,
 
b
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
_
e
q
!
(
a
n
s
w
e
r
e
d
(
&
h
o
s
t
)
,
 
S
i
d
e
b
a
r
T
y
p
e
s
:
:
o
f
(
[
a
,
 
b
,
 
c
]
)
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
a
n
s
w
e
r
e
d
(
&
h
o
s
t
)
,
 
S
i
d
e
b
a
r
T
y
p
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
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
W
i
t
h
 
n
o
 
d
e
p
a
r
t
u
r
e
 
a
n
d
 
n
o
 
r
a
d
a
r
 
m
a
r
k
 
t
o
 
t
a
k
e
,
 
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
 
n
o
t
 
t
a
k
e
n
 
 
 
 
/
/
/
 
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
,
 
s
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
 
s
t
i
l
l
 
s
t
a
n
d
s
;
 
a
 
 
 
 
/
/
/
 
w
a
i
t
i
n
g
 
m
a
r
k
 
i
s
 
t
a
k
e
n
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
a
k
i
n
g
_
n
o
t
h
i
n
g
_
k
e
e
p
s
_
t
h
e
_
c
a
p
t
u
r
e
d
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
f
r
a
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
t
a
k
e
_
d
e
p
a
r
t
e
d
_
s
e
n
d
e
r
s
(
)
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
h
o
s
t
.
f
r
a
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
_
e
q
!
(
h
o
s
t
.
s
n
a
p
s
h
o
t
_
c
o
s
t
s
.
g
e
t
(
)
.
c
a
p
t
u
r
e
s
,
 
1
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
D
e
b
u
g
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
m
a
r
k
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
[
(
3
,
 
4
)
]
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
,
 
S
o
m
e
(
v
e
c
!
[
(
3
,
 
4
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
 
 
 
 
/
/
/
 
A
 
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
 
c
a
p
t
u
r
e
s
 
t
h
e
 
h
o
m
e
 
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
e
 
s
i
d
e
b
a
r
;
 
t
a
k
i
n
g
 
t
h
e
 
 
 
 
/
/
/
 
r
a
d
a
r
 
m
a
r
k
s
 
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
 
u
p
 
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
 
k
e
e
p
 
i
t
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
 
t
h
a
t
 
 
 
 
/
/
/
 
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
 
i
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
 
w
o
r
l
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
i
c
k
_
l
e
n
t
_
a
f
t
e
r
_
i
t
s
_
s
e
t
u
p
_
p
u
b
l
i
s
h
e
s
_
t
h
e
_
f
r
a
m
e
_
a
l
r
e
a
d
y
_
c
a
p
t
u
r
e
d
(
)
 
{
 
 
 
 
 
 
 
 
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
)
)
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
D
e
b
u
g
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
m
a
r
k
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
[
(
3
,
 
4
)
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
h
o
s
t
.
f
r
a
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
_
e
q
!
(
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
,
 
S
o
m
e
(
v
e
c
!
[
(
3
,
 
4
)
]
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
r
u
n
t
i
m
e
,
 
_
)
 
=
 
h
o
s
t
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
_
|
 
B
o
x
:
:
n
e
w
(
(
)
)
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
h
o
s
t
.
s
n
a
p
s
h
o
t
_
c
o
s
t
s
.
g
e
t
(
)
.
c
a
p
t
u
r
e
s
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
_
f
i
n
d
s
_
a
_
r
u
n
n
i
n
g
_
j
o
b
_
w
i
t
h
o
u
t
_
w
a
i
t
i
n
g
_
a
n
d
_
a
n
_
e
n
d
e
d
_
o
n
e
_
w
a
i
t
s
_
l
e
n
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
)
)
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
T
i
c
k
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
7
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
g
o
,
 
w
a
i
t
)
 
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
m
p
s
c
:
:
c
h
a
n
n
e
l
:
:
<
(
)
>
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
m
o
v
e
 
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
 
 
 
 
 
 
 
 
 
 
 
 
w
a
i
t
.
r
e
c
v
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
8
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
4
1
_
u
3
2
)
 
 
 
 
 
 
 
 
}
)
)
)
;
 
 
 
 
 
 
 
 
/
/
 
S
t
i
l
l
 
r
u
n
n
i
n
g
:
 
t
h
e
 
c
a
l
l
 
r
e
t
u
r
n
s
 
a
t
 
o
n
c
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
!
h
o
s
t
.
j
o
b
_
e
n
d
e
d
(
)
)
;
 
 
 
 
 
 
 
 
g
o
.
s
e
n
d
(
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
 
 
 
 
 
 
 
 
w
h
i
l
e
 
!
h
o
s
t
.
j
o
b
_
e
n
d
e
d
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
y
i
e
l
d
_
n
o
w
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
/
/
 
E
n
d
e
d
,
 
b
u
t
 
s
t
i
l
l
 
l
e
n
t
:
 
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
 
j
o
b
'
s
 
f
r
a
m
e
 
u
n
t
i
l
 
t
h
e
 
p
a
s
s
 
 
 
 
 
 
 
 
/
/
 
c
o
l
l
e
c
t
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
,
 
w
h
i
c
h
 
n
e
e
d
s
 
n
o
 
w
a
i
t
 
a
n
d
 
i
s
 
n
o
t
 
e
a
r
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
_
e
q
!
(
h
o
s
t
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
 
7
)
;
 
 
 
 
 
 
 
 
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
u
3
2
>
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
,
 
4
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
h
o
s
t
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
 
8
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
h
o
s
t
.
l
e
n
t
_
j
o
b
s
,
 
h
o
s
t
.
e
a
r
l
y
_
r
e
t
u
r
n
s
)
,
 
(
1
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
 
a
_
p
a
s
s
_
g
o
e
s
_
o
n
_
o
n
l
y
_
o
n
c
e
_
t
h
e
_
j
o
b
_
e
n
d
e
d
_
a
n
d
_
i
t
s
_
e
n
d
_
w
a
k
e
s
_
t
h
e
_
l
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
)
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
w
o
k
e
n
 
=
 
A
r
c
:
:
n
e
w
(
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
3
2
:
:
n
e
w
(
0
)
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
e
r
 
=
 
A
r
c
:
:
c
l
o
n
e
(
&
w
o
k
e
n
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
s
e
t
_
w
a
k
e
(
A
r
c
:
:
n
e
w
(
m
o
v
e
 
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
c
o
u
n
t
e
r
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
S
e
q
C
s
t
)
;
 
 
 
 
 
 
 
 
}
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
g
o
,
 
w
a
i
t
)
 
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
m
p
s
c
:
:
c
h
a
n
n
e
l
:
:
<
(
)
>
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
m
o
v
e
 
|
_
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
w
a
i
t
.
r
e
c
v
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
 
 
 
 
 
 
 
 
 
 
 
 
B
o
x
:
:
n
e
w
(
(
)
)
 
 
 
 
 
 
 
 
}
)
)
)
;
 
 
 
 
 
 
 
 
/
/
 
R
u
n
n
i
n
g
:
 
a
 
p
a
s
s
 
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
 
i
t
,
 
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
o
l
d
 
t
o
 
w
a
i
t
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
h
o
s
t
.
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
(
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
_
e
q
!
(
w
o
k
e
n
.
l
o
a
d
(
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
S
e
q
C
s
t
)
,
 
0
)
;
 
 
 
 
 
 
 
 
g
o
.
s
e
n
d
(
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
 
 
 
 
 
 
 
 
w
h
i
l
e
 
w
o
k
e
n
.
l
o
a
d
(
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
S
e
q
C
s
t
)
 
=
=
 
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
y
i
e
l
d
_
n
o
w
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
(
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
_
e
q
!
(
(
h
o
s
t
.
l
e
n
t
_
j
o
b
s
,
 
h
o
s
t
.
e
a
r
l
y
_
r
e
t
u
r
n
s
)
,
 
(
1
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
 
a
_
n
e
w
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
d
r
o
p
s
_
t
h
e
_
l
a
s
t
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
_
a
n
d
_
a
_
j
o
b
_
p
a
n
i
c
_
r
e
a
c
h
e
s
_
t
h
e
_
c
a
l
l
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
_
|
 
B
o
x
:
:
n
e
w
(
(
)
)
)
)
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
_
|
 
p
a
n
i
c
!
(
"
t
i
c
k
 
f
a
i
l
e
d
"
)
)
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
a
u
g
h
t
 
=
 
s
t
d
:
:
p
a
n
i
c
:
:
c
a
t
c
h
_
u
n
w
i
n
d
(
s
t
d
:
:
p
a
n
i
c
:
:
A
s
s
e
r
t
U
n
w
i
n
d
S
a
f
e
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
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
;
 
 
 
 
 
 
 
 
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
!
(
c
a
u
g
h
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
)
;
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
r
u
n
t
i
m
e
 
c
a
m
e
 
b
a
c
k
 
w
i
t
h
 
t
h
e
 
p
a
n
i
c
.
 
 
 
 
 
 
 
 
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
(
)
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
!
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
_
|
 
B
o
x
:
:
n
e
w
(
(
)
)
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
 
f
r
a
m
e
_
z
e
r
o
_
r
e
s
e
t
s
_
t
h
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
_
r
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
t
a
l
l
s
_
d
o
_
n
o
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
o
s
t
.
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
.
c
o
m
p
a
r
e
_
g
a
t
e
(
)
,
 
N
o
n
e
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
h
e
c
k
s
u
m
(
0
x
1
_
0
5
,
 
0
x
d
e
a
d
_
b
e
e
f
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
h
o
s
t
.
c
h
e
c
k
s
u
m
_
h
i
s
t
o
r
y
(
)
.
g
e
t
(
0
x
0
5
)
,
 
0
x
d
e
a
d
_
b
e
e
f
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
h
o
s
t
.
c
h
e
c
k
s
u
m
_
h
i
s
t
o
r
y
(
)
.
g
e
t
(
0
x
2
_
0
5
)
,
 
0
x
d
e
a
d
_
b
e
e
f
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
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
.
c
o
m
p
a
r
e
_
g
a
t
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
F
r
a
m
e
I
n
f
o
C
o
m
p
a
r
e
G
a
t
e
:
:
n
e
w
(
0
x
1
_
0
5
,
 
0
)
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
/
/
 
I
n
s
t
a
l
l
i
n
g
 
a
 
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
t
a
i
n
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
 
r
i
n
g
,
 
a
s
 
a
 
l
a
u
n
c
h
 
d
o
e
s
.
 
 
 
 
 
 
 
 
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
h
o
s
t
.
c
h
e
c
k
s
u
m
_
h
i
s
t
o
r
y
(
)
.
g
e
t
(
0
x
0
5
)
,
 
0
x
d
e
a
d
_
b
e
e
f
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
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
.
c
o
m
p
a
r
e
_
g
a
t
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
F
r
a
m
e
I
n
f
o
C
o
m
p
a
r
e
G
a
t
e
:
:
n
e
w
(
0
x
1
_
0
5
,
 
0
)
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
h
e
c
k
s
u
m
(
0
,
 
0
x
1
2
3
4
_
5
6
7
8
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
h
o
s
t
.
c
h
e
c
k
s
u
m
_
h
i
s
t
o
r
y
(
)
.
g
e
t
(
0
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
_
e
q
!
(
h
o
s
t
.
c
h
e
c
k
s
u
m
_
h
i
s
t
o
r
y
(
)
.
g
e
t
(
0
x
0
5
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
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
.
c
o
m
p
a
r
e
_
g
a
t
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
F
r
a
m
e
I
n
f
o
C
o
m
p
a
r
e
G
a
t
e
:
:
n
e
w
(
0
,
 
2
5
6
)
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
h
e
c
k
s
u
m
(
1
,
 
0
x
1
2
3
4
_
5
6
7
8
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
h
o
s
t
.
c
h
e
c
k
s
u
m
_
h
i
s
t
o
r
y
(
)
.
g
e
t
(
1
)
,
 
0
x
1
2
3
4
_
5
6
7
8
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
r
a
m
e
_
i
n
f
o
_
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
_
s
t
a
r
t
s
_
a
t
_
f
r
a
m
e
_
2
5
6
_
a
n
d
_
r
e
a
d
s
_
c
u
r
r
e
n
t
_
c
h
e
c
k
s
u
m
(
)
 
{
 
 
 
 
 
 
 
 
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
h
e
c
k
s
u
m
(
0
,
 
1
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
h
e
c
k
s
u
m
(
2
5
5
,
 
0
x
1
1
2
2
_
3
3
4
4
)
;
 
 
 
 
 
 
 
 
l
e
t
 
i
n
f
o
 
=
 
|
f
r
a
m
e
,
 
c
h
e
c
k
s
u
m
|
 
F
r
a
m
e
I
n
f
o
 
{
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
_
i
d
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
n
t
_
f
r
a
m
e
:
 
f
r
a
m
e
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
 
 
 
 
 
 
 
 
 
 
 
 
t
i
m
i
n
g
_
w
o
r
d
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
d
e
l
a
y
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
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
.
c
o
m
p
a
r
e
_
f
r
a
m
e
_
i
n
f
o
(
i
n
f
o
(
2
5
5
,
 
0
)
,
 
2
5
5
)
,
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
f
a
l
s
e
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
h
e
c
k
s
u
m
(
2
5
6
,
 
0
x
5
5
6
6
_
7
7
8
8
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
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
m
p
a
r
e
_
f
r
a
m
e
_
i
n
f
o
(
i
n
f
o
(
2
5
6
,
 
0
x
5
5
6
6
_
7
7
8
8
)
,
 
2
5
6
)
,
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
t
r
u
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
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
m
p
a
r
e
_
f
r
a
m
e
_
i
n
f
o
(
i
n
f
o
(
2
5
6
,
 
0
x
9
9
)
,
 
2
5
6
)
,
 
 
 
 
 
 
 
 
 
 
 
 
E
r
r
(
C
h
e
c
k
s
u
m
M
i
s
m
a
t
c
h
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
_
i
d
:
 
2
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
n
t
_
f
r
a
m
e
:
 
2
5
6
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
d
e
l
a
y
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
i
s
t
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
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
o
c
a
l
_
c
h
e
c
k
s
u
m
:
 
0
x
5
5
6
6
_
7
7
8
8
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
m
o
t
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
:
 
0
x
9
9
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
f
i
r
s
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
f
r
a
m
e
_
o
p
e
n
s
_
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
t
a
r
t
u
p
_
g
r
a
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
h
e
c
k
s
u
m
(
7
3
,
 
0
x
1
2
3
4
_
5
6
7
8
)
;
 
 
 
 
 
 
 
 
l
e
t
 
i
n
f
o
 
=
 
F
r
a
m
e
I
n
f
o
 
{
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
_
i
d
:
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
n
t
_
f
r
a
m
e
:
 
7
3
,
 
 
 
 
 
 
 
 
 
 
 
 
c
h
e
c
k
s
u
m
:
 
0
x
1
2
3
4
_
5
6
7
8
,
 
 
 
 
 
 
 
 
 
 
 
 
t
i
m
i
n
g
_
w
o
r
d
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
d
e
l
a
y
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
h
o
s
t
.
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
.
c
o
m
p
a
r
e
_
f
r
a
m
e
_
i
n
f
o
(
i
n
f
o
,
 
7
3
)
,
 
O
k
(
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
 
n
o
n
z
e
r
o
_
c
h
e
c
k
s
u
m
_
r
e
s
t
a
r
t
_
u
s
e
s
_
f
r
a
m
e
_
p
l
u
s
_
2
5
6
_
a
s
_
t
i
m
e
r
_
p
e
r
i
o
d
(
)
 
{
 
 
 
 
 
 
 
 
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
h
e
c
k
s
u
m
(
1
0
0
,
 
0
x
1
2
3
4
_
5
6
7
8
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
c
h
e
c
k
s
u
m
_
h
i
s
t
o
r
y
(
1
0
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
h
o
s
t
.
c
h
e
c
k
s
u
m
_
h
i
s
t
o
r
y
(
)
.
g
e
t
(
1
0
0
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
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
.
c
o
m
p
a
r
e
_
g
a
t
e
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
F
r
a
m
e
I
n
f
o
C
o
m
p
a
r
e
G
a
t
e
:
:
n
e
w
(
1
0
0
,
 
3
5
6
)
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
i
n
f
o
 
=
 
|
f
r
a
m
e
,
 
c
h
e
c
k
s
u
m
|
 
F
r
a
m
e
I
n
f
o
 
{
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
_
i
d
:
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
e
v
e
n
t
_
f
r
a
m
e
:
 
f
r
a
m
e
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
 
 
 
 
 
 
 
 
 
 
 
 
t
i
m
i
n
g
_
w
o
r
d
:
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
d
e
l
a
y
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
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
.
c
o
m
p
a
r
e
_
f
r
a
m
e
_
i
n
f
o
(
i
n
f
o
(
4
5
5
,
 
1
)
,
 
4
5
5
)
,
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
f
a
l
s
e
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
h
o
s
t
.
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
h
e
c
k
s
u
m
(
4
5
6
,
 
0
x
8
7
6
5
_
4
3
2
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
 
 
 
 
 
 
 
 
 
 
 
 
h
o
s
t
.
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
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
m
p
a
r
e
_
f
r
a
m
e
_
i
n
f
o
(
i
n
f
o
(
4
5
6
,
 
0
x
8
7
6
5
_
4
3
2
1
)
,
 
4
5
6
)
,
 
 
 
 
 
 
 
 
 
 
 
 
O
k
(
t
r
u
e
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
}