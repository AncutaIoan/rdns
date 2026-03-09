# DNS Message Format

A DNS message is used for both **queries** and **responses** in the Domain Name System.  
Each DNS message contains **five sections**:

1. Header
2. Question
3. Answer
4. Authority
5. Additional

---

# DNS Message Structure Diagram

```
+---------------------+
|        Header       |
|      (12 bytes)     |
+---------------------+
|                     |
|      Question       |
|     (Variable)      |
|                     |
+---------------------+
|                     |
|       Answer        |
|     (Variable)      |
|                     |
+---------------------+
|                     |
|      Authority      |
|     (Variable)      |
|                     |
+---------------------+
|                     |
|     Additional      |
|     (Variable)      |
|                     |
+---------------------+
```

---

# 1. Header Section (12 bytes)

| Field | Size | Description |
|------|------|-------------|
| ID | 16 bits | Identifier assigned by the program generating the query |
| QR | 1 bit | Query (0) or Response (1) |
| Opcode | 4 bits | Type of query |
| AA | 1 bit | Authoritative Answer |
| TC | 1 bit | Truncated message |
| RD | 1 bit | Recursion Desired |
| RA | 1 bit | Recursion Available |
| Z | 3 bits | Reserved |
| RCODE | 4 bits | Response code |
| QDCOUNT | 16 bits | Number of questions |
| ANCOUNT | 16 bits | Number of answer records |
| NSCOUNT | 16 bits | Number of authority records |
| ARCOUNT | 16 bits | Number of additional records |

---

# DNS Header Layout

```
0                   15
+---------------------+
|         ID          |
+--+----+--+--+--+----+
|QR|Opcode|AA|TC|RD|RA|
+--+----+--+--+--+----+
| Z  |    RCODE       |
+---------------------+
|      QDCOUNT        |
+---------------------+
|      ANCOUNT        |
+---------------------+
|      NSCOUNT        |
+---------------------+
|      ARCOUNT        |
+---------------------+
```

---

# 2. Question Section

Defines the query being asked.

| Field | Description |
|------|-------------|
| QNAME | Domain name being queried |
| QTYPE | Record type (A, AAAA, MX, CNAME, etc.) |
| QCLASS | Usually IN (Internet) |

Example:

```
QNAME: www.example.com
QTYPE: A
QCLASS: IN
```

---

# 3. Answer Section

Contains resource records that answer the query.

| Field | Description |
|------|-------------|
| NAME | Domain name |
| TYPE | Record type |
| CLASS | Usually IN |
| TTL | Time to live |
| RDLENGTH | Length of resource data |
| RDATA | Actual data (IP, domain, etc.) |

Example:

```
NAME: www.example.com
TYPE: A
CLASS: IN
TTL: 3600
RDLENGTH: 4
RDATA: 93.184.216.34
```

---

# 4. Authority Section

Contains authoritative DNS servers.

| Field | Description |
|------|-------------|
| NAME | Domain name |
| TYPE | Usually NS |
| CLASS | IN |
| TTL | Time to live |
| RDLENGTH | Length of data |
| RDATA | Authoritative name server |

Example:

```
NAME: example.com
TYPE: NS
CLASS: IN
TTL: 86400
RDATA: ns1.example.com
```

---

# 5. Additional Section

Provides additional information for resolution.

| Field | Description |
|------|-------------|
| NAME | Domain name |
| TYPE | Record type |
| CLASS | IN |
| TTL | Time to live |
| RDLENGTH | Length |
| RDATA | Additional data |

Example:

```
NAME: ns1.example.com
TYPE: A
CLASS: IN
TTL: 86400
RDATA: 192.0.2.1
```

---

# Complete DNS Packet Layout

```
+--------------------------------------------------+
|                     Header                       |
| ID | Flags | QDCOUNT | ANCOUNT | NSCOUNT | ARCOUNT|
+--------------------------------------------------+
|                    Question                      |
| QNAME                                           |
| QTYPE                                           |
| QCLASS                                          |
+--------------------------------------------------+
|                     Answer                       |
| NAME | TYPE | CLASS | TTL | RDLENGTH | RDATA     |
+--------------------------------------------------+
|                    Authority                     |
| NAME | TYPE | CLASS | TTL | RDLENGTH | RDATA     |
+--------------------------------------------------+
|                    Additional                    |
| NAME | TYPE | CLASS | TTL | RDLENGTH | RDATA     |
+--------------------------------------------------+
```
