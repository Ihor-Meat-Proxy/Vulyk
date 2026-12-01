

# ApiTokenPublic


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**createdAt** | **OffsetDateTime** |  |  |
|**id** | **UUID** |  |  |
|**lastUsedAt** | **OffsetDateTime** |  |  [optional] |
|**name** | **String** |  |  |
|**permissions** | **List&lt;String&gt;** | Allowlisted project permission strings (&#x60;view_project&#x60;, …). |  |
|**projectId** | **UUID** | Project this token is scoped to (null only for revoked legacy rows). |  [optional] |
|**revokedAt** | **OffsetDateTime** |  |  [optional] |
|**tokenPrefix** | **String** |  |  |



