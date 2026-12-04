---
title: Backend Architecture
theme: corporate
---

# System Architecture

A high-level overview of the platform.

![System Overview](./assets/system-overview.png)

---

# Request Flow

```mermaid
sequenceDiagram
    participant C as Client
    participant G as API Gateway
    participant S as Backend
    participant D as Database

    C->>G: HTTP Request
    G->>S: Forward Request
    S->>D: Query
    D-->>S: Result
    S-->>G: Response
    G-->>C: HTTP Response
```

---

# Infrastructure

![Infrastructure](./assets/infrastructure.png)

```mermaid
flowchart TD
    A[Client] --> B[Load Balancer]
    B --> C[API Gateway]
    C --> D[Backend Services]
    D --> E[(MongoDB)]
    D --> F[(Redis)]
    D --> G[(ClickHouse)]
```
