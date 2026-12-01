
# OutboundWebhookEndpointPublic


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`enabled` | boolean
`events` | Array&lt;string&gt;
`has_secret` | boolean
`id` | string
`name` | string
`project_id` | string
`updated_at` | Date
`url` | string

## Example

```typescript
import type { OutboundWebhookEndpointPublic } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "enabled": null,
  "events": null,
  "has_secret": null,
  "id": null,
  "name": null,
  "project_id": null,
  "updated_at": null,
  "url": null,
} satisfies OutboundWebhookEndpointPublic

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as OutboundWebhookEndpointPublic
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


